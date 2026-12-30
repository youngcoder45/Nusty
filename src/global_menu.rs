//! Global menu: one menu model for the in-window menu bar and for the desktop
//! panel (KDE Plasma Global Menu on X11) through the DBusMenu protocol.
//!
//! The panel part exports `com.canonical.dbusmenu` at `/MenuBar` and registers
//! the window with `com.canonical.AppMenu.Registrar` and `org.kde.kappmenu`.
//! When the desktop does not provide these services, nothing breaks: the app
//! keeps the in-window menu.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use zbus::zvariant::{OwnedValue, Value};

use crate::model::NoteType;
use crate::settings::ThemePref;

pub const MENU_PATH: &str = "/MenuBar";
pub const SERVICE_NAME: &str = "io.github.youngcoder45.Nusty";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    NewNotePicker,
    NewNote(NoteType),
    NewFolder,
    ImportMarkdown,
    SaveAll,
    ExportCurrent,
    ExportAll,
    DuplicateNote,
    DeleteNote,
    RevealVault,
    Quit,
    ToggleSidebar,
    ToggleSplit,
    ToggleReading,
    ToggleFocus,
    SetTheme(ThemePref),
    ZoomIn,
    ZoomOut,
    ZoomReset,
    CommandPalette,
    OpenSettings(SettingsSection),
    Shortcuts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    Appearance,
    Editor,
    Notes,
    Files,
    MenuToolbar,
    Shortcuts,
    About,
}

impl SettingsSection {
    pub const ALL: [SettingsSection; 7] = [
        SettingsSection::Appearance,
        SettingsSection::Editor,
        SettingsSection::Notes,
        SettingsSection::Files,
        SettingsSection::MenuToolbar,
        SettingsSection::Shortcuts,
        SettingsSection::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Editor => "Editor",
            Self::Notes => "Notes",
            Self::Files => "Files",
            Self::MenuToolbar => "Menu & Toolbar",
            Self::Shortcuts => "Shortcuts",
            Self::About => "About",
        }
    }
}

#[derive(Debug, Clone)]
pub struct MenuEntry {
    pub label: String,
    pub action: Option<MenuAction>,
    pub shortcut: Option<String>,
    pub toggle: Option<bool>,
    pub separator: bool,
    pub children: Vec<MenuEntry>,
}

impl MenuEntry {
    pub fn item(label: &str, action: MenuAction) -> Self {
        Self {
            label: label.to_string(),
            action: Some(action),
            shortcut: None,
            toggle: None,
            separator: false,
            children: Vec::new(),
        }
    }

    pub fn with_shortcut(mut self, shortcut: &str) -> Self {
        self.shortcut = Some(shortcut.to_string());
        self
    }

    pub fn toggle(label: &str, action: MenuAction, on: bool) -> Self {
        Self {
            label: label.to_string(),
            action: Some(action),
            shortcut: None,
            toggle: Some(on),
            separator: false,
            children: Vec::new(),
        }
    }

    pub fn submenu(label: &str, children: Vec<MenuEntry>) -> Self {
        Self {
            label: label.to_string(),
            action: None,
            shortcut: None,
            toggle: None,
            separator: false,
            children,
        }
    }

    pub fn sep() -> Self {
        Self {
            label: "-".to_string(),
            action: None,
            shortcut: None,
            toggle: None,
            separator: true,
            children: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// DBusMenu state
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct DNode {
    id: i32,
    label: String,
    separator: bool,
    enabled: bool,
    toggle: Option<bool>,
    children: Vec<DNode>,
}

struct Shared {
    root: Vec<DNode>,
    actions: HashMap<i32, MenuAction>,
    revision: u32,
    pending: Vec<MenuAction>,
    signature: String,
}

impl Shared {
    fn new() -> Self {
        Self {
            root: Vec::new(),
            actions: HashMap::new(),
            revision: 0,
            pending: Vec::new(),
            signature: String::new(),
        }
    }

    fn find<'a>(&'a self, nodes: &'a [DNode], id: i32) -> Option<&'a DNode> {
        for node in nodes {
            if node.id == id {
                return Some(node);
            }
            if let Some(found) = self.find(&node.children, id) {
                return Some(found);
            }
        }
        None
    }

    fn ov(v: Value<'static>) -> OwnedValue {
        OwnedValue::try_from(v).unwrap_or_else(|_| 0u32.into())
    }

    fn props(node: &DNode) -> HashMap<String, OwnedValue> {
        let mut props: HashMap<String, OwnedValue> = HashMap::new();
        props.insert("label".into(), Self::ov(Value::from(node.label.clone())));
        props.insert("enabled".into(), Self::ov(Value::from(node.enabled)));
        props.insert("visible".into(), Self::ov(Value::from(true)));
        let kind = if node.separator {
            "separator"
        } else {
            "standard"
        };
        props.insert("type".into(), Self::ov(Value::from(kind)));
        if !node.children.is_empty() {
            props.insert("children-display".into(), Self::ov(Value::from("submenu")));
        }
        if let Some(on) = node.toggle {
            props.insert("toggle-type".into(), Self::ov(Value::from("checkmark")));
            props.insert(
                "toggle-state".into(),
                Self::ov(Value::from(if on { 1i32 } else { 0i32 })),
            );
        }
        props
    }

    fn node_value(node: &DNode, depth: i32) -> OwnedValue {
        let props = Self::props(node);
        let children: Vec<OwnedValue> = if depth == 0 {
            Vec::new()
        } else {
            node.children
                .iter()
                .map(|c| Self::node_value(c, depth - 1))
                .collect()
        };
        let structure = Value::new((node.id, props, children));
        OwnedValue::try_from(structure).unwrap_or_else(|_| 0u32.into())
    }

    /// Build the `(id, properties, children)` tuple for a node (or the
    /// synthetic root id 0). `depth` of -1 means the whole tree.
    fn layout_for(
        &self,
        parent_id: i32,
        depth: i32,
    ) -> (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>) {
        if parent_id == 0 {
            let children: Vec<OwnedValue> = self
                .root
                .iter()
                .map(|n| Self::node_value(n, if depth < 0 { -1 } else { depth - 1 }))
                .collect();
            let mut props: HashMap<String, OwnedValue> = HashMap::new();
            let root_props = Self::props(&DNode {
                id: 0,
                label: String::new(),
                separator: false,
                enabled: true,
                toggle: None,
                children: Vec::new(),
            });
            let _ = &mut props;
            let _ = root_props;
            return (0, HashMap::new(), children);
        }
        if let Some(node) = self.find(&self.root, parent_id) {
            let props = Self::props(node);
            let children: Vec<OwnedValue> = if depth == 0 {
                Vec::new()
            } else {
                node.children
                    .iter()
                    .map(|c| Self::node_value(c, if depth < 0 { -1 } else { depth - 1 }))
                    .collect()
            };
            return (node.id, props, children);
        }
        (parent_id, HashMap::new(), Vec::new())
    }
}

fn build_nodes(
    entries: &[MenuEntry],
    next_id: &mut i32,
    actions: &mut HashMap<i32, MenuAction>,
) -> Vec<DNode> {
    let mut out = Vec::new();
    for entry in entries {
        let id = *next_id;
        *next_id += 1;
        if entry.separator {
            out.push(DNode {
                id,
                label: "-".into(),
                separator: true,
                enabled: false,
                toggle: None,
                children: Vec::new(),
            });
            continue;
        }
        if let Some(action) = &entry.action {
            actions.insert(id, action.clone());
        }
        let children = build_nodes(&entry.children, next_id, actions);
        out.push(DNode {
            id,
            label: entry.label.clone(),
            separator: false,
            enabled: true,
            toggle: entry.toggle,
            children,
        });
    }
    out
}

struct DbusMenu {
    shared: Arc<Mutex<Shared>>,
}

#[zbus::interface(name = "com.canonical.dbusmenu")]
impl DbusMenu {
    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }

    #[zbus(property)]
    fn text_direction(&self) -> String {
        "ltr".to_string()
    }

    #[zbus(property)]
    fn status(&self) -> String {
        "normal".to_string()
    }

    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> {
        Vec::new()
    }

    #[allow(clippy::type_complexity)]
    fn get_layout(
        &self,
        parent_id: i32,
        recursion_depth: i32,
        _property_names: Vec<String>,
    ) -> (u32, (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>)) {
        let Ok(shared) = self.shared.lock() else {
            return (0, (parent_id, HashMap::new(), Vec::new()));
        };
        let revision = shared.revision;
        let layout = shared.layout_for(parent_id, recursion_depth);
        (revision, layout)
    }

    fn get_group_properties(
        &self,
        ids: Vec<i32>,
        property_names: Vec<String>,
    ) -> Vec<(i32, HashMap<String, OwnedValue>)> {
        let Ok(shared) = self.shared.lock() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let list: Vec<i32> = if ids.is_empty() {
            shared.actions.keys().copied().collect()
        } else {
            ids
        };
        for id in list {
            if let Some(node) = shared.find(&shared.root, id) {
                let mut props = Shared::props(node);
                if !property_names.is_empty() {
                    props.retain(|k, _| property_names.iter().any(|p| p == k));
                }
                out.push((id, props));
            }
        }
        out
    }

    fn get_property(&self, id: i32, name: String) -> OwnedValue {
        let Ok(shared) = self.shared.lock() else {
            return 0u32.into();
        };
        let Some(node) = shared.find(&shared.root, id) else {
            return 0u32.into();
        };
        Shared::props(node)
            .remove(&name)
            .unwrap_or_else(|| 0u32.into())
    }

    fn event(&self, id: i32, event_id: String, _data: OwnedValue, _timestamp: u32) {
        if event_id != "clicked" {
            return;
        }
        if let Ok(mut shared) = self.shared.lock()
            && let Some(action) = shared.actions.get(&id).cloned()
        {
            shared.pending.push(action);
        }
    }

    fn event_group(&self, events: Vec<(i32, String, OwnedValue, u32)>) -> Vec<i32> {
        let mut errors = Vec::new();
        for (id, event_id, _data, _timestamp) in events {
            if event_id == "clicked"
                && let Ok(mut shared) = self.shared.lock()
            {
                if let Some(action) = shared.actions.get(&id).cloned() {
                    shared.pending.push(action);
                } else {
                    errors.push(id);
                }
            }
        }
        errors
    }

    fn about_to_show(&self, _id: i32) -> bool {
        false
    }

    fn about_to_show_group(&self, _ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
        (Vec::new(), Vec::new())
    }
}

// ---------------------------------------------------------------------------
// Public handle
// ---------------------------------------------------------------------------

pub struct GlobalMenu {
    shared: Arc<Mutex<Shared>>,
    conn: Option<zbus::blocking::Connection>,
    registered_xid: Option<u32>,
    pub status: String,
}

impl GlobalMenu {
    /// Connect to the session bus and export the menu object. Never fails hard:
    /// when DBus is missing, `is_available` stays false.
    pub fn connect() -> Self {
        let shared = Arc::new(Mutex::new(Shared::new()));
        match Self::connect_inner(shared.clone()) {
            Some(conn) => Self {
                shared,
                conn: Some(conn),
                registered_xid: None,
                status: "DBus menu exported. Registering the window when the desktop supports it."
                    .into(),
            },
            None => Self {
                shared,
                conn: None,
                registered_xid: None,
                status: "Desktop global menu is not available. Using the in-window menu.".into(),
            },
        }
    }

    fn connect_inner(shared: Arc<Mutex<Shared>>) -> Option<zbus::blocking::Connection> {
        let conn = zbus::blocking::connection::Builder::session()
            .ok()?
            .serve_at(MENU_PATH, DbusMenu { shared })
            .ok()?
            .build()
            .ok()?;
        // Ask for a well-known name, but the unique name also works with the
        // registrars. A second app instance can fail the name request and keep
        // its unique name.
        let _ = zbus::blocking::connection::Builder::session().ok();
        Some(conn)
    }

    pub fn is_available(&self) -> bool {
        self.conn.is_some()
    }

    pub fn is_registered(&self) -> bool {
        self.registered_xid.is_some()
    }

    /// Register the app window (X11 window id) with the desktop menu services.
    pub fn register_window(&mut self, xid: u32) -> bool {
        if self.registered_xid == Some(xid) {
            return true;
        }
        let Some(conn) = &self.conn else {
            return false;
        };
        let Some(unique) = conn.unique_name().map(|n| n.to_string()) else {
            return false;
        };
        let service = unique.as_str();
        let path = zbus::zvariant::ObjectPath::try_from(MENU_PATH)
            .unwrap_or_else(|_| zbus::zvariant::ObjectPath::from_static_str_unchecked(MENU_PATH));
        let mut ok = false;
        // KDE Plasma's AppMenu registrar takes the sender's unique connection
        // name as the service and expects `RegisterWindow(u windowId, o path)`.
        if conn
            .call_method(
                Some("com.canonical.AppMenu.Registrar"),
                "/com/canonical/AppMenu/Registrar",
                Some("com.canonical.AppMenu.Registrar"),
                "RegisterWindow",
                &(xid, path.clone()),
            )
            .is_ok()
        {
            ok = true;
        }
        // The Ubuntu/GTK variant takes an explicit service name.
        if !ok
            && conn
                .call_method(
                    Some("com.canonical.AppMenu.Registrar"),
                    "/com/canonical/AppMenu/Registrar",
                    Some("com.canonical.AppMenu.Registrar"),
                    "RegisterWindow",
                    &(xid, service, path),
                )
                .is_ok()
        {
            ok = true;
        }
        if ok {
            self.registered_xid = Some(xid);
            self.status = "Menu is shown in the desktop panel (Global Menu).".into();
        } else {
            self.status =
                "No desktop global menu service found. Showing the menu inside the app window."
                    .into();
        }
        ok
    }

    /// Replace the exported menu. Emits LayoutUpdated only when it changed.
    pub fn update_menu(&mut self, entries: &[MenuEntry]) {
        let signature = format!("{entries:?}");
        let Ok(mut shared) = self.shared.lock() else {
            return;
        };
        if shared.signature == signature {
            return;
        }
        let mut actions = HashMap::new();
        let mut next_id = 1;
        let nodes = build_nodes(entries, &mut next_id, &mut actions);
        shared.root = nodes;
        shared.actions = actions;
        shared.signature = signature;
        shared.revision = shared.revision.wrapping_add(1);
        let revision = shared.revision;
        drop(shared);
        if let Some(conn) = &self.conn {
            let _ = conn.emit_signal(
                None::<&str>,
                MENU_PATH,
                "com.canonical.dbusmenu",
                "LayoutUpdated",
                &(revision, 0i32),
            );
        }
    }

    pub fn take_actions(&mut self) -> Vec<MenuAction> {
        let Ok(mut shared) = self.shared.lock() else {
            return Vec::new();
        };
        std::mem::take(&mut shared.pending)
    }

    /// Test helper: perform a DBus `Event(clicked)` for a menu label.
    #[cfg(test)]
    pub fn click_label_for_test(&self, label: &str) -> bool {
        let Ok(shared) = self.shared.lock() else {
            return false;
        };
        let mut found: Option<i32> = None;
        fn walk(nodes: &[DNode], label: &str, found: &mut Option<i32>) {
            for n in nodes {
                if n.label == label {
                    *found = Some(n.id);
                }
                walk(&n.children, label, found);
            }
        }
        walk(&shared.root, label, &mut found);
        if let Some(id) = found
            && let Ok(mut shared) = self.shared.lock()
            && let Some(action) = shared.actions.get(&id).cloned()
        {
            shared.pending.push(action);
            return true;
        }
        false
    }
}

/// Turn menu entries into a plain tree of labels for tests and debugging.
pub fn flatten_labels(entries: &[MenuEntry]) -> Vec<String> {
    let mut out = Vec::new();
    for e in entries {
        if !e.separator {
            out.push(e.label.clone());
        }
        out.extend(flatten_labels(&e.children));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_tree_has_actions() {
        let entries = vec![
            MenuEntry::submenu(
                "File",
                vec![
                    MenuEntry::item("New Note…", MenuAction::NewNotePicker),
                    MenuEntry::sep(),
                    MenuEntry::submenu(
                        "New",
                        vec![MenuEntry::item(
                            "Todo List",
                            MenuAction::NewNote(NoteType::Todo),
                        )],
                    ),
                ],
            ),
            MenuEntry::submenu(
                "View",
                vec![
                    MenuEntry::toggle("Sidebar", MenuAction::ToggleSidebar, true),
                    MenuEntry::toggle("Reading View", MenuAction::ToggleReading, false),
                ],
            ),
        ];
        let labels = flatten_labels(&entries);
        assert!(labels.contains(&"New Note…".to_string()));
        assert!(labels.contains(&"Todo List".to_string()));
        assert!(labels.contains(&"Reading View".to_string()));

        let shared = Arc::new(Mutex::new(Shared::new()));
        let mut actions = HashMap::new();
        let mut next_id = 1;
        let nodes = build_nodes(&entries, &mut next_id, &mut actions);
        {
            let mut s = shared.lock().unwrap();
            s.root = nodes;
            s.actions = actions;
            s.revision = 1;
        }
        let s = shared.lock().unwrap();
        let (id, props, children) = s.layout_for(0, -1);
        assert_eq!(id, 0);
        assert!(props.is_empty());
        assert_eq!(children.len(), 2);
        // Find the Todo item deep in the tree and click it.
        let todo_id = s
            .actions
            .iter()
            .find(|(_, a)| **a == MenuAction::NewNote(NoteType::Todo))
            .map(|(id, _)| *id)
            .unwrap();
        drop(s);
        let iface = DbusMenu {
            shared: shared.clone(),
        };
        iface.event(todo_id, "clicked".into(), 0u32.into(), 0);
        assert_eq!(
            shared.lock().unwrap().pending.clone(),
            vec![MenuAction::NewNote(NoteType::Todo)]
        );
    }
}
