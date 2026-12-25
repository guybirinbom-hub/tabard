//! Everything the menus, shortcuts and the finder can do, in one table.

use crate::app::{App, Dialog};
use crate::{icons, pen};
use crate::studio::{layer_label, Studio};
use crate::widgets::scrolled;
use eframe::egui::{self, Key, KeyboardShortcut, Modifiers};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    New,
    Open,
    Save,
    SaveAs,
    SaveCopy,
    Import,
    Export,
    Artwork,
    Versions,
    Settings,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Duplicate,
    Delete,
    SelectAll,
    FlipAcross,
    FlipDown,
    Forward,
    Backward,
    Find,
    Fit,
    ZoomIn,
    ZoomOut,
    Grid,
    Snap,
    ToolPanel,
    SidePanel,
    Eyes,
    Theme,
    Shortcuts,
    Tour,
    About,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Menu {
    File,
    Edit,
    View,
    Help,
}

pub struct Command {
    pub action: Action,
    pub menu: Menu,
    pub icon: &'static str,
    pub name: &'static str,
    pub keys: Option<KeyboardShortcut>,
    /// Starts a new group in the menu.
    pub gap: bool,
}

const fn cmd(action: Action, menu: Menu, icon: &'static str, name: &'static str) -> Command {
    Command { action, menu, icon, name, keys: None, gap: false }
}

impl Command {
    const fn on(mut self, modifiers: Modifiers, key: Key) -> Command {
        self.keys = Some(KeyboardShortcut::new(modifiers, key));
        self
    }

    /// Browsers keep these keys for themselves.
    const fn on_desktop(self, modifiers: Modifiers, key: Key) -> Command {
        if cfg!(target_arch = "wasm32") { self } else { self.on(modifiers, key) }
    }

    const fn gap(mut self) -> Command {
        self.gap = true;
        self
    }

    /// Works while text is being typed.
    fn while_typing(&self) -> bool {
        self.menu == Menu::File || self.action == Action::Find
    }
}

const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers::COMMAND.plus(Modifiers::SHIFT);
const PLAIN: Modifiers = Modifiers::NONE;

pub const ALL: &[Command] = &[
    cmd(Action::New, Menu::File, icons::FILE_PLUS, "New").on_desktop(CTRL, Key::N),
    cmd(Action::Open, Menu::File, icons::FOLDER_OPEN, "Open…").on(CTRL, Key::O),
    cmd(Action::Versions, Menu::File, icons::CLOCK_COUNTER_CLOCKWISE, "Earlier versions…"),
    cmd(Action::Save, Menu::File, icons::FLOPPY_DISK, "Save").on(CTRL, Key::S).gap(),
    cmd(Action::SaveAs, Menu::File, icons::FLOPPY_DISK_BACK, "Save as…").on(CTRL_SHIFT, Key::S),
    cmd(Action::SaveCopy, Menu::File, icons::COPY, "Continue in a copy"),
    cmd(Action::Import, Menu::File, icons::UPLOAD_SIMPLE, "Import artwork or a picture…").gap(),
    cmd(Action::Export, Menu::File, icons::EXPORT, "Export pictures…").on(CTRL, Key::E),
    cmd(Action::Artwork, Menu::File, icons::COPYRIGHT, "About the artwork…"),
    cmd(Action::Settings, Menu::File, icons::GEAR, "Settings…").on(CTRL, Key::Comma).gap(),
    cmd(Action::Quit, Menu::File, icons::SIGN_OUT, "Quit").on(CTRL, Key::Q),
    cmd(Action::Undo, Menu::Edit, icons::ARROW_U_UP_LEFT, "Undo").on(CTRL, Key::Z),
    cmd(Action::Redo, Menu::Edit, icons::ARROW_U_UP_RIGHT, "Redo").on(CTRL_SHIFT, Key::Z),
    cmd(Action::Cut, Menu::Edit, icons::SCISSORS, "Cut").on(CTRL, Key::X).gap(),
    cmd(Action::Copy, Menu::Edit, icons::COPY, "Copy").on(CTRL, Key::C),
    cmd(Action::Paste, Menu::Edit, icons::CLIPBOARD, "Paste").on(CTRL, Key::V),
    cmd(Action::Duplicate, Menu::Edit, icons::STACK_SIMPLE, "Duplicate").on(CTRL, Key::D),
    cmd(Action::Delete, Menu::Edit, icons::TRASH, "Delete").on(PLAIN, Key::Delete),
    cmd(Action::SelectAll, Menu::Edit, icons::SELECTION_ALL, "Select everything").on(CTRL, Key::A).gap(),
    cmd(Action::FlipAcross, Menu::Edit, icons::FLIP_HORIZONTAL, "Mirror sideways").on(Modifiers::SHIFT, Key::H),
    cmd(Action::FlipDown, Menu::Edit, icons::FLIP_VERTICAL, "Mirror upside down").on(Modifiers::SHIFT, Key::V),
    cmd(Action::Forward, Menu::Edit, icons::ARROW_UP, "Bring forward").on(PLAIN, Key::CloseBracket).gap(),
    cmd(Action::Backward, Menu::Edit, icons::ARROW_DOWN, "Send backward").on(PLAIN, Key::OpenBracket),
    cmd(Action::Find, Menu::View, icons::MAGNIFYING_GLASS, "Find anything…").on(CTRL, Key::K),
    cmd(Action::Fit, Menu::View, icons::CORNERS_OUT, "Fit to window").on(PLAIN, Key::Num0).gap(),
    cmd(Action::ZoomIn, Menu::View, icons::MAGNIFYING_GLASS_PLUS, "Zoom in").on(PLAIN, Key::Plus),
    cmd(Action::ZoomOut, Menu::View, icons::MAGNIFYING_GLASS_MINUS, "Zoom out").on(PLAIN, Key::Minus),
    cmd(Action::Grid, Menu::View, icons::GRID_FOUR, "Grid").on(PLAIN, Key::G).gap(),
    cmd(Action::Snap, Menu::View, icons::MAGNET, "Snap to guides").on(PLAIN, Key::M),
    cmd(Action::ToolPanel, Menu::View, icons::SIDEBAR_SIMPLE, "Tool panel").on(CTRL, Key::B).gap(),
    cmd(Action::SidePanel, Menu::View, icons::STACK, "Layers and details").on(CTRL, Key::L),
    cmd(Action::Eyes, Menu::View, icons::EYE, "Through other eyes").gap(),
    cmd(Action::Theme, Menu::View, icons::SUN, "Light or dark"),
    cmd(Action::Shortcuts, Menu::Help, icons::KEYBOARD, "Keyboard and mouse").on(PLAIN, Key::F1),
    cmd(Action::Tour, Menu::Help, icons::COMPASS, "Show me around"),
    cmd(Action::About, Menu::Help, icons::INFO, "About Tabard").gap(),
];

pub fn get(action: Action) -> &'static Command {
    ALL.iter().find(|c| c.action == action).expect("every action is in the table")
}

/// A page in a browser has no window to quit, and all it saves are new files.
pub fn exists(action: Action) -> bool {
    cfg!(not(target_arch = "wasm32")) || !matches!(action, Action::Quit | Action::SaveAs)
}

/// "Ctrl+]" where egui says "Ctrl+CloseBracket".
pub fn keys_text(ctx: &egui::Context, keys: &KeyboardShortcut) -> String {
    let text = ctx.format_shortcut(keys);
    let sign = match keys.logical_key {
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Comma => ",",
        Key::Plus => "+",
        Key::Minus => "-",
        _ => return text,
    };
    text.replace(keys.logical_key.name(), sign)
}

/// "Undo (Ctrl+Z)".
pub fn tip(ctx: &egui::Context, action: Action) -> String {
    let c = get(action);
    let name = c.name.trim_end_matches('…');
    c.keys.map_or_else(|| name.into(), |k| format!("{name} ({})", keys_text(ctx, &k)))
}

/// A button for a command; it says which keys do the same.
pub fn button(app: &mut App, ui: &mut egui::Ui, icon: &str, action: Action) {
    let ctx = ui.ctx().clone();
    if crate::widgets::icon_button_if(ui, icon, &tip(&ctx, action), enabled(app, action)).clicked() {
        run(app, &ctx, action);
    }
}

/// The state of a command that switches something.
pub fn is_on(app: &App, action: Action) -> Option<bool> {
    match action {
        Action::Grid => Some(app.canvas.grid),
        Action::Snap => Some(app.canvas.snap),
        Action::ToolPanel => Some(app.tool_open),
        Action::SidePanel => Some(app.side_open),
        _ => None,
    }
}

pub fn enabled(app: &App, action: Action) -> bool {
    let s = &app.studio;
    let selected = s.selected_layers();
    let reachable = matches!(get(action).menu, Menu::File | Menu::Help) || matches!(action, Action::Find | Action::Theme);
    // The contact sheet hides the canvas, but not the panels.
    let unseen = app.styles.sheet_open() && !matches!(action, Action::Undo | Action::Redo | Action::ToolPanel | Action::SidePanel | Action::Eyes);
    if (app.is_covered() || unseen) && !reachable {
        return false;
    }
    match action {
        Action::Undo => pen::undoes(app) || s.can_undo(),
        Action::Redo => if pen::redoes(app) { app.pen.can_redo() } else { s.can_redo() },
        Action::Copy | Action::Duplicate => !selected.is_empty(),
        Action::Cut | Action::Delete => selected.iter().any(|l| !l.locked),
        Action::Forward | Action::Backward => s.can_restack(action == Action::Forward) && selected.iter().any(|l| !l.locked),
        // Bands have no sides to swap.
        Action::FlipAcross | Action::FlipDown => selected.iter().any(|l| !l.locked && l.visible && l.transform().is_some()),
        Action::Paste => s.can_paste(),
        Action::Quit => exists(action),
        _ => true,
    }
}

/// Copies the selected layers. The system gets their names: with nothing on its clipboard it would
/// not report that the keys for pasting were pressed.
pub fn copy(s: &mut Studio, ctx: &egui::Context) {
    s.copy_selected();
    let names: Vec<String> = s.selected_layers().into_iter().map(layer_label).collect();
    if !names.is_empty() {
        ctx.copy_text(names.join(", "));
    }
}

pub fn run(app: &mut App, ctx: &egui::Context, action: Action) {
    if !enabled(app, action) {
        return;
    }
    let (undo_point, redo_point) = (pen::undoes(app), pen::redoes(app));
    let s = &mut app.studio;
    match action {
        Action::New => app.start_new(),
        Action::Open | Action::Import => app.files.open(),
        Action::Save => app.save(),
        Action::SaveAs => app.save_as(),
        Action::SaveCopy => app.continue_in_copy(ctx),
        Action::Export => app.panels.export_open = true,
        Action::Artwork => app.panels.charges.credits_open = true,
        Action::Versions => app.dialog = Some(Dialog::Versions),
        Action::Settings => app.dialog = Some(Dialog::Settings),
        Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        // The same as the keys do while a line is being drawn.
        Action::Undo if undo_point => app.pen.undo_points(1),
        Action::Redo if redo_point => app.pen.redo_points(1),
        Action::Undo => s.undo(),
        Action::Redo => s.redo(),
        Action::Cut => {
            copy(s, ctx);
            s.delete_selected();
        }
        Action::Copy => copy(s, ctx),
        Action::Paste => s.paste(),
        Action::Duplicate => s.duplicate_selected(),
        Action::Delete => s.delete_selected(),
        Action::SelectAll => s.select_all(),
        Action::FlipAcross => s.each_selected(|l| crate::canvas::flip(l, true)),
        Action::FlipDown => s.each_selected(|l| crate::canvas::flip(l, false)),
        Action::Forward => s.restack(1),
        Action::Backward => s.restack(-1),
        Action::Find => app.dialog = Some(Dialog::Find(crate::finder::State::new(&app.studio.doc))),
        Action::Fit => app.canvas.fit(),
        Action::ZoomIn => app.canvas.zoom_by(1.25, egui::Vec2::ZERO),
        Action::ZoomOut => app.canvas.zoom_by(0.8, egui::Vec2::ZERO),
        Action::Grid => app.canvas.grid = !app.canvas.grid,
        Action::Snap => app.canvas.snap = !app.canvas.snap,
        Action::ToolPanel => app.show_tool_panel(!app.tool_open),
        Action::SidePanel => app.show_side_panel(!app.side_open),
        Action::Eyes => app.in_use.open_eyes(),
        Action::Theme => app.settings.flip_theme(ctx),
        Action::Shortcuts => app.dialog = Some(Dialog::Shortcuts),
        Action::Tour => {
            app.uncover();
            // It begins as soon as the canvas is there.
            (app.tour, app.settings.tour_done) = (None, false);
        }
        Action::About => app.dialog = Some(Dialog::About),
    }
}

/// Plain keys such as Delete and Escape belong to a control that has the focus, or to an open popup.
pub fn keys_taken(ctx: &egui::Context) -> bool {
    ctx.memory(|m| m.focused().is_some()) || egui::Popup::is_any_open(ctx)
}

/// Runs whatever command was typed. `drawing`: the pen is in use and has the editing keys.
pub fn shortcuts(app: &mut App, ctx: &egui::Context, drawing: bool) {
    let typing = ctx.text_edit_focused() || app.canvas.typing.is_some();
    let taken = keys_taken(ctx);
    // The clipboard keys also arrive as events, which `App::shortcuts` acts on. In browsers they come
    // as both, and everything would be pasted twice.
    let clipboard = |c: &&Command| matches!(c.action, Action::Cut | Action::Copy | Action::Paste);
    let mut list: Vec<_> = ALL.iter().filter(|c| !clipboard(c)).filter_map(|c| c.keys.map(|k| (c, k))).collect();
    // Shift first: egui ignores an extra Shift when matching the plain combination.
    list.sort_by_key(|(_, k)| !k.modifiers.shift);
    for (c, keys) in list {
        let blocked = (drawing && c.menu == Menu::Edit) || (typing && !c.while_typing()) || (taken && keys.modifiers == PLAIN && keys.logical_key != Key::F1);
        let presses = if blocked { 0 } else { ctx.input_mut(|i| i.count_and_consume_key(keys.modifiers, keys.logical_key)) };
        // Quick presses come together when a frame takes long, and each of them counts.
        let by_steps = matches!(c.action, Action::Undo | Action::Redo | Action::Forward | Action::Backward | Action::ZoomIn | Action::ZoomOut);
        for _ in 0..if by_steps { presses } else { presses.min(1) } {
            run(app, ctx, c.action);
        }
    }
}

pub fn menu(app: &mut App, ui: &mut egui::Ui, menu: Menu) {
    ui.set_width(250.0);
    scrolled(ui, |ui| items(app, ui, menu));
}

fn items(app: &mut App, ui: &mut egui::Ui, menu: Menu) {
    for c in ALL.iter().filter(|c| c.menu == menu && exists(c.action)) {
        if c.gap {
            ui.separator();
        }
        let icon = match is_on(app, c.action) {
            Some(true) => icons::CHECK,
            _ => c.icon,
        };
        let mut b = egui::Button::new(format!("{icon}  {}", c.name)).frame_when_inactive(false).min_size(egui::vec2(ui.available_width(), 28.0));
        if let Some(k) = &c.keys {
            b = b.shortcut_text(keys_text(ui.ctx(), k));
        }
        if ui.add_enabled(enabled(app, c.action), b).clicked() {
            ui.close();
            let ctx = ui.ctx().clone();
            run(app, &ctx, c.action);
        }
        if c.action == Action::Open {
            recent(app, ui);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn recent(app: &mut App, ui: &mut egui::Ui) {
    let list = app.settings.recent.clone();
    ui.add_enabled_ui(!list.is_empty(), |ui| {
        ui.menu_button(format!("{}  Open recent", icons::FOLDER_OPEN), |ui| {
            for path in &list {
                let p = std::path::Path::new(path);
                let name = p.file_stem().unwrap_or(p.as_os_str()).to_string_lossy();
                if ui.add(egui::Button::new(name).frame_when_inactive(false).min_size(egui::vec2(200.0, 28.0))).on_hover_text(path).clicked() {
                    // Says why it cannot be opened if it is gone.
                    app.files.open_path(p.to_path_buf());
                    if !p.exists() {
                        app.settings.recent.retain(|r| r != path);
                    }
                    ui.close();
                }
            }
        });
    });
}

#[cfg(target_arch = "wasm32")]
fn recent(_: &mut App, _: &mut egui::Ui) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_commands_share_a_key() {
        let keys: Vec<_> = ALL.iter().filter_map(|c| c.keys).collect();
        for (i, k) in keys.iter().enumerate() {
            assert!(!keys[..i].contains(k), "{k:?}");
        }
    }
}
