//! Rebindable keyboard shortcuts.
//!
//! Format decision (todo.md): a flat `action = chord` file beside
//! `settings.conf`, not JSON. The whole keymap is two dozen lines of text that
//! a user can read and a diff can review; serde would be a dependency and a
//! derive for something `split_once('=')` already handles. Import and export
//! are a file copy, which is what "import/export a keybindings file" means in
//! practice.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use gtk4::gdk;

use crate::i18n::n;

/// Everything that can carry a shortcut. The tool entries are deliberately
/// separate actions: they are allowed to share a key and cycle (AGENTS.md).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Action {
    Open,
    Export,
    Undo,
    Redo,
    PlayPause,
    SelectAll,
    Delete,
    ShowShortcuts,
    ToolText,
    ToolRect,
    ToolEllipse,
    ToolArrow,
    ToolCrop,
    ToggleSnap,
    FrameDelete,
    FrameDuplicate,
    FrameCut,
    FrameCopy,
    FramePaste,
    FrameReverse,
    ZoomToSelection,
    StripZoomIn,
    StripZoomOut,
    StripZoomReset,
    RevealFrame,
    MirrorHorizontal,
    MirrorVertical,
    FadeIn,
    FadeOut,
    LoopFade,
}

use Action::*;

/// Order is the order the shortcuts window lists them in.
pub const ACTIONS: [Action; 30] = [
    Open,
    Export,
    Undo,
    Redo,
    PlayPause,
    SelectAll,
    Delete,
    ShowShortcuts,
    ToolText,
    ToolRect,
    ToolEllipse,
    ToolArrow,
    ToolCrop,
    ToggleSnap,
    FrameDelete,
    FrameDuplicate,
    FrameCut,
    FrameCopy,
    FramePaste,
    FrameReverse,
    ZoomToSelection,
    StripZoomIn,
    StripZoomOut,
    StripZoomReset,
    RevealFrame,
    MirrorHorizontal,
    MirrorVertical,
    FadeIn,
    FadeOut,
    LoopFade,
];

impl Action {
    /// Stable key in the config file.
    pub fn id(self) -> &'static str {
        match self {
            Open => "open",
            Export => "export",
            Undo => "undo",
            Redo => "redo",
            PlayPause => "play-pause",
            SelectAll => "select-all",
            Delete => "delete",
            ShowShortcuts => "show-shortcuts",
            ToolText => "tool-text",
            ToolRect => "tool-rectangle",
            ToolEllipse => "tool-ellipse",
            ToolArrow => "tool-arrow",
            ToolCrop => "tool-crop",
            ToggleSnap => "toggle-snap",
            FrameDelete => "frame-delete",
            FrameDuplicate => "frame-duplicate",
            FrameCut => "frame-cut",
            FrameCopy => "frame-copy",
            FramePaste => "frame-paste",
            FrameReverse => "frame-reverse",
            ZoomToSelection => "zoom-to-selection",
            StripZoomIn => "strip-zoom-in",
            StripZoomOut => "strip-zoom-out",
            StripZoomReset => "strip-zoom-reset",
            RevealFrame => "reveal-frame",
            MirrorHorizontal => "mirror-horizontal",
            MirrorVertical => "mirror-vertical",
            FadeIn => "fade-in",
            FadeOut => "fade-out",
            LoopFade => "loop-fade",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Open => n("Open"),
            Export => n("Export GIF"),
            Undo => n("Undo"),
            Redo => n("Redo"),
            PlayPause => n("Play/pause"),
            SelectAll => n("Select all frames"),
            Delete => n("Delete selection"),
            ShowShortcuts => n("Keyboard shortcuts"),
            ToolText => n("Text tool"),
            ToolRect => n("Rectangle tool"),
            ToolEllipse => n("Ellipse tool"),
            ToolArrow => n("Arrow tool"),
            // Translators: Draws a box on the canvas for cropping or zooming.
            ToolCrop => n("Crop tool"),
            // Translators: Toggles pulling dragged overlays onto the canvas edges and centre lines.
            ToggleSnap => n("Snap to edges and center"),
            FrameDelete => n("Delete frames"),
            FrameDuplicate => n("Duplicate frames"),
            FrameCut => n("Cut frames"),
            FrameCopy => n("Copy frames"),
            // Translators: Inserts the cut or copied frames after the frame on screen.
            FramePaste => n("Paste frames"),
            FrameReverse => n("Reverse frames"),
            // Translators: Fills the canvas from the crop box, on the frame on screen.
            ZoomToSelection => n("Zoom this frame"),
            // Translators: Makes the frame thumbnails in the timeline strip larger.
            StripZoomIn => n("Zoom in the frame strip"),
            // Translators: Makes the frame thumbnails in the timeline strip smaller.
            StripZoomOut => n("Zoom out the frame strip"),
            StripZoomReset => n("Reset the frame strip zoom"),
            // Translators: Scrolls the timeline strip to the frame on screen.
            RevealFrame => n("Show this frame in the timeline"),
            // Translators: Flips the frames in scope left to right.
            MirrorHorizontal => n("Mirror horizontally"),
            // Translators: Flips the frames in scope top to bottom.
            MirrorVertical => n("Mirror vertically"),
            // Translators: Opens a dialog that fades the frames in scope in from a solid color.
            FadeIn => n("Fade in…"),
            // Translators: Opens a dialog that fades the frames in scope out to a solid color.
            FadeOut => n("Fade out…"),
            // Translators: Blends the last frames into the first so the animation loops without a cut.
            LoopFade => n("Cross-fade the loop…"),
        }
    }

    pub fn group(self) -> &'static str {
        match self {
            Open | Export => n("File"),
            Undo | Redo | Delete | SelectAll | ShowShortcuts | PlayPause => n("Edit"),
            ToolText | ToolRect | ToolEllipse | ToolArrow | ToolCrop | ToggleSnap => n("Tools"),
            FrameDelete | FrameDuplicate | FrameReverse | ZoomToSelection => n("Frames"),
            FrameCut | FrameCopy | FramePaste => n("Frames"),
            StripZoomIn | StripZoomOut | StripZoomReset | RevealFrame => n("Frames"),
            // Translators: Menu and shortcut group for mirror, fade and loop cross-fade.
            MirrorHorizontal | MirrorVertical | FadeIn | FadeOut | LoopFade => n("Effects"),
        }
    }

    /// Tools share a key on purpose, so a clash between two of them is a cycle,
    /// not a mistake to warn about.
    pub fn is_tool(self) -> bool {
        matches!(
            self,
            ToolText | ToolRect | ToolEllipse | ToolArrow | ToolCrop
        )
    }
}

/// A modifier *held* during a canvas drag, rather than a chord pressed on its
/// own. Separate from `Action` because a chord needs a key and these are the
/// modifier alone: Impasto's transform tool reads Alt, Shift and Ctrl this way
/// (`BaseTransformTool.OnMouseDown`), and they are rebindable here for the same
/// reason every other shortcut is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Modal {
    Rotate,
    KeepAspect,
    FromCenter,
}

pub const MODALS: [Modal; 3] = [Modal::Rotate, Modal::KeepAspect, Modal::FromCenter];

impl Modal {
    pub fn id(self) -> &'static str {
        match self {
            Modal::Rotate => "canvas-rotate",
            Modal::KeepAspect => "canvas-keep-aspect",
            Modal::FromCenter => "canvas-from-center",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            // Translators: Held while dragging an overlay on the canvas.
            Modal::Rotate => n("Rotate instead of move"),
            Modal::KeepAspect => n("Keep the aspect ratio"),
            Modal::FromCenter => n("Resize from the center"),
        }
    }
}

/// A set of held modifiers. Empty means unbound, which is never satisfied.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Mods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Mods {
    pub fn is_empty(self) -> bool {
        self == Mods::default()
    }

    /// The modifiers a key event's mask says are down.
    fn from_mask(state: gdk::ModifierType) -> Self {
        Mods {
            ctrl: state.contains(gdk::ModifierType::CONTROL_MASK),
            shift: state.contains(gdk::ModifierType::SHIFT_MASK),
            alt: state.contains(gdk::ModifierType::ALT_MASK),
        }
    }

    /// The modifiers now down, given the key that was pressed. A key press
    /// reports the state *before* itself, so a bare Alt has to be read off the
    /// key name rather than the mask.
    pub fn from_event(key: gdk::Key, state: gdk::ModifierType) -> Option<Self> {
        let mut mods = Mods::from_mask(state);
        match key.name()?.as_str() {
            name if name.starts_with("Control") => mods.ctrl = true,
            name if name.starts_with("Shift") => mods.shift = true,
            name if name.starts_with("Alt") || name.starts_with("Meta") => mods.alt = true,
            _ => return None,
        }
        Some(mods)
    }

    pub fn parse(text: &str) -> Self {
        let mut mods = Mods::default();
        for part in text.split('+').map(str::trim).filter(|p| !p.is_empty()) {
            mods.add(part);
        }
        mods
    }

    /// Hold the modifier `token` names, as a config file spells it. False when
    /// it names none, which in a chord makes it the key.
    fn add(&mut self, token: &str) -> bool {
        match token.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => self.ctrl = true,
            "shift" => self.shift = true,
            "alt" | "meta" => self.alt = true,
            _ => return false,
        }
        true
    }

    /// Whether these modifiers are all down. A superset is still a match, so
    /// Alt+Shift can rotate and constrain at once.
    pub fn held(self, state: gdk::ModifierType) -> bool {
        !self.is_empty()
            && (!self.ctrl || state.contains(gdk::ModifierType::CONTROL_MASK))
            && (!self.shift || state.contains(gdk::ModifierType::SHIFT_MASK))
            && (!self.alt || state.contains(gdk::ModifierType::ALT_MASK))
    }

    pub fn display(self) -> String {
        let mut out = Vec::new();
        if self.ctrl {
            out.push("Ctrl");
        }
        if self.alt {
            out.push("Alt");
        }
        if self.shift {
            out.push("Shift");
        }
        out.join("+")
    }
}

/// One chord. `alt` is here because a user may bind it, not because anything
/// ships bound to it.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Chord {
    pub mods: Mods,
    /// gdk key name, lowercased when it is a plain letter.
    pub key: String,
}

impl Chord {
    #[cfg(test)]
    pub fn new(ctrl: bool, shift: bool, alt: bool, key: &str) -> Self {
        Chord {
            mods: Mods { ctrl, shift, alt },
            key: normalize(key),
        }
    }

    pub fn from_event(key: gdk::Key, state: gdk::ModifierType) -> Option<Self> {
        let name = key.name()?.to_string();
        // A bare modifier is not a chord; it is the user still pressing one.
        if ["Control", "Shift", "Alt", "Meta"]
            .iter()
            .any(|m| name.starts_with(m))
        {
            return None;
        }
        Some(Chord {
            mods: Mods::from_mask(state),
            key: normalize(&name),
        })
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut chord = Chord {
            mods: Mods::default(),
            key: String::new(),
        };
        for part in text.split('+').map(str::trim).filter(|p| !p.is_empty()) {
            if !chord.mods.add(part) {
                chord.key = normalize(part);
            }
        }
        (!chord.key.is_empty()).then_some(chord)
    }

    /// Shift is only part of the identity of a letter chord. On a punctuation
    /// key the shift is how you type the character at all: Ctrl+? is Ctrl+Shift
    /// +slash on most layouts, and demanding the flag would make it unbindable.
    fn shift_matters(&self) -> bool {
        self.key.len() == 1 && self.key.chars().all(|c| c.is_ascii_alphanumeric())
    }

    pub fn matches(&self, other: &Chord) -> bool {
        self.mods.ctrl == other.mods.ctrl
            && self.mods.alt == other.mods.alt
            && self.key == other.key
            && (!self.shift_matters() || self.mods.shift == other.mods.shift)
    }

    /// What the tooltips and the shortcuts window show.
    pub fn display(&self) -> String {
        let mut out = String::new();
        if self.mods.ctrl {
            out.push_str("Ctrl+");
        }
        if self.mods.alt {
            out.push_str("Alt+");
        }
        if self.mods.shift && self.shift_matters() {
            out.push_str("Shift+");
        }
        out.push_str(&pretty(&self.key));
        out
    }

    /// GTK accelerator syntax (`<Control>z`) for a menu item's "accel"
    /// attribute, which is how a `PopoverMenu` is told about a shortcut it does
    /// not own: ours belong to one capture-phase key controller keyed by this
    /// keymap (`window::install_shortcuts`), not to a `GtkApplication` accel
    /// table, so GTK cannot find them by action name. `None` for a key name GDK
    /// does not know, where `gtk_accelerator_parse` would fail and the item
    /// would show nothing rather than a wrong label.
    pub fn accel(&self) -> Option<String> {
        let key = gdk_key_name(&self.key)?;
        let mut out = String::new();
        if self.mods.ctrl {
            out.push_str("<Control>");
        }
        if self.mods.alt {
            out.push_str("<Alt>");
        }
        // Same rule as `display`: no phantom Shift on a punctuation key.
        if self.mods.shift && self.shift_matters() {
            out.push_str("<Shift>");
        }
        out.push_str(&key);
        Some(out)
    }
}

fn normalize(name: &str) -> String {
    let name = name.trim();
    match name.to_ascii_lowercase().as_str() {
        "question" | "?" => "question".into(),
        "space" => "space".into(),
        "del" => "delete".into(),
        other => other.into(),
    }
}

fn pretty(key: &str) -> String {
    match key {
        "question" => "?".into(),
        "space" => "Space".into(),
        k if k.chars().count() == 1 => k.to_ascii_uppercase(),
        k => capitalize(k),
    }
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

/// GDK's own spelling of a stored key name. A chord lowercases the name so that
/// a hand-edited file and a keypress compare equal, but `gdk_keyval_from_name`
/// is a case-sensitive lookup and GDK writes named keys mixed case (`Delete`,
/// `Page_Up`, `KP_Add`). Letters, digits and punctuation are lowercase there
/// too, so the stored name is tried first and the capitalized one second.
fn gdk_key_name(key: &str) -> Option<String> {
    if gdk::Key::from_name(key).is_some() {
        return Some(key.to_string());
    }
    let name = key
        .split('_')
        .map(|part| match part {
            // The prefixes GDK writes in caps rather than capitalized.
            "kp" | "iso" => part.to_ascii_uppercase(),
            part => capitalize(part),
        })
        .collect::<Vec<_>>()
        .join("_");
    gdk::Key::from_name(name.as_str()).map(|_| name)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Keymap {
    /// An action may have more than one chord; Ctrl+Y and Ctrl+Shift+Z both
    /// redo, and taking that away to simplify the type would be a regression.
    binds: HashMap<Action, Vec<Chord>>,
    /// Modifiers held during a canvas drag. One each, because "hold two
    /// different things to rotate" is not a thing anyone wants.
    modals: HashMap<Modal, Mods>,
}

impl Default for Keymap {
    fn default() -> Self {
        let mut binds = HashMap::new();
        let mut set = |action: Action, chords: &[&str]| {
            binds.insert(
                action,
                chords.iter().filter_map(|c| Chord::parse(c)).collect(),
            );
        };
        set(Open, &["Ctrl+O"]);
        set(Export, &["Ctrl+E"]);
        set(Undo, &["Ctrl+Z"]);
        set(Redo, &["Ctrl+Shift+Z", "Ctrl+Y"]);
        set(PlayPause, &["space"]);
        set(SelectAll, &["Ctrl+A"]);
        set(Delete, &["Delete"]);
        set(ShowShortcuts, &["Ctrl+?"]);
        set(ToolText, &["T"]);
        set(ToolRect, &["R"]);
        set(ToolEllipse, &["O"]);
        set(ToolArrow, &["A"]);
        set(ToolCrop, &["C"]);
        set(ToggleSnap, &["Ctrl+Alt+G"]);
        set(FrameDelete, &[]);
        set(FrameDuplicate, &["Ctrl+D"]);
        set(FrameCut, &["Ctrl+X"]);
        set(FrameCopy, &["Ctrl+C"]);
        set(FramePaste, &["Ctrl+V"]);
        set(FrameReverse, &[]);
        set(ZoomToSelection, &[]);
        set(StripZoomIn, &["Ctrl+Up", "Ctrl+plus", "Ctrl+equal"]);
        set(StripZoomOut, &["Ctrl+Down", "Ctrl+minus"]);
        set(StripZoomReset, &["Ctrl+0"]);
        set(RevealFrame, &["F"]);
        for effect in [MirrorHorizontal, MirrorVertical, FadeIn, FadeOut, LoopFade] {
            set(effect, &[]);
        }

        // Impasto's transform tool: Alt rotates, Shift keeps the aspect ratio,
        // Ctrl resizes from the center.
        let modals = HashMap::from([
            (
                Modal::Rotate,
                Mods {
                    alt: true,
                    ..Default::default()
                },
            ),
            (
                Modal::KeepAspect,
                Mods {
                    shift: true,
                    ..Default::default()
                },
            ),
            (
                Modal::FromCenter,
                Mods {
                    ctrl: true,
                    ..Default::default()
                },
            ),
        ]);
        Keymap { binds, modals }
    }
}

impl Keymap {
    pub fn load() -> Self {
        let mut map = Keymap::default();
        let Some(path) = path() else { return map };
        match std::fs::read_to_string(&path) {
            Ok(text) => map.apply(&text),
            Err(_) => map.save_to(&path),
        }
        map
    }

    /// A line names an action and everything it is bound to. A line with no
    /// chords unbinds; a line naming an unknown action is ignored, so a file
    /// from a newer version does not lose the bindings it does understand.
    pub fn apply(&mut self, text: &str) {
        for (key, value) in crate::settings::entries(text) {
            if let Some(modal) = MODALS.iter().find(|m| m.id() == key) {
                self.modals.insert(*modal, Mods::parse(value));
                continue;
            }
            let Some(action) = ACTIONS.iter().find(|a| a.id() == key) else {
                continue;
            };
            self.binds
                .insert(*action, value.split(',').filter_map(Chord::parse).collect());
        }
    }

    pub fn chords(&self, action: Action) -> &[Chord] {
        self.binds.get(&action).map_or(&[], Vec::as_slice)
    }

    /// Every action this chord fires, in `ACTIONS` order. More than one is only
    /// legitimate for tools, which cycle.
    pub fn actions_for(&self, chord: &Chord) -> Vec<Action> {
        ACTIONS
            .iter()
            .copied()
            .filter(|a| self.chords(*a).iter().any(|c| c.matches(chord)))
            .collect()
    }

    pub fn set(&mut self, action: Action, chords: Vec<Chord>) {
        self.binds.insert(action, chords);
    }

    pub fn mods(&self, modal: Modal) -> Mods {
        self.modals.get(&modal).copied().unwrap_or_default()
    }

    pub fn set_mods(&mut self, modal: Modal, mods: Mods) {
        self.modals.insert(modal, mods);
    }

    /// Actions whose chord collides with a different action's, excluding the
    /// tool-cycling case. This is what the editor paints red.
    pub fn conflicts(&self) -> Vec<Action> {
        ACTIONS
            .iter()
            .copied()
            .filter(|a| {
                self.chords(*a).iter().any(|c| {
                    self.actions_for(c)
                        .iter()
                        .any(|b| *b != *a && !(a.is_tool() && b.is_tool()))
                })
            })
            .collect()
    }

    /// "Undo (Ctrl+Z)" — tooltips are built, never typed, so a rebind moves
    /// them (AGENTS.md, Keybindings).
    pub fn tip(&self, text: &str, action: Action) -> String {
        match self.chords(action).first() {
            Some(chord) => format!("{text} ({})", chord.display()),
            None => text.to_string(),
        }
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from(
            "# gifkino keybindings\n\
             # One action per line. Separate alternatives with a comma;\n\
             # leave the right side empty to unbind.\n\n",
        );
        for action in ACTIONS {
            let chords: Vec<String> = self.chords(action).iter().map(Chord::display).collect();
            out.push_str(&format!("{} = {}\n", action.id(), chords.join(", ")));
        }
        out.push_str("\n# Modifiers held while dragging an overlay on the canvas.\n");
        for modal in MODALS {
            out.push_str(&format!(
                "{} = {}\n",
                modal.id(),
                self.mods(modal).display()
            ));
        }
        out
    }

    pub fn save(&self) {
        if let Some(path) = path() {
            self.save_to(&path);
        }
    }

    fn save_to(&self, path: &Path) {
        crate::settings::write_best_effort(path, &self.to_text());
    }
}

pub fn path() -> Option<PathBuf> {
    Some(crate::settings::path()?.with_file_name("keybindings.conf"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chords_round_trip_through_their_display_form() {
        for text in ["Ctrl+Z", "Ctrl+Shift+Z", "Space", "Delete", "T", "Ctrl+?"] {
            let chord = Chord::parse(text).expect(text);
            assert_eq!(
                Chord::parse(&chord.display()),
                Some(chord.clone()),
                "{text} -> {}",
                chord.display()
            );
        }
        // The file is hand-edited, so casing and spacing must not matter.
        assert_eq!(Chord::parse(" ctrl + z "), Chord::parse("Ctrl+Z"));
        assert_eq!(Chord::parse(""), None);
        assert_eq!(
            Chord::parse("Ctrl"),
            None,
            "a modifier alone is not a chord"
        );
    }

    /// Shift distinguishes Ctrl+Z from Ctrl+Shift+Z, but on punctuation it is
    /// just how the character is typed.
    #[test]
    fn shift_is_part_of_a_letter_chord_and_not_of_a_symbol_one() {
        let undo = Chord::parse("Ctrl+Z").unwrap();
        let redo = Chord::parse("Ctrl+Shift+Z").unwrap();
        assert!(!undo.matches(&redo));
        assert!(undo.matches(&Chord::new(true, false, false, "z")));

        let help = Chord::parse("Ctrl+?").unwrap();
        assert!(help.matches(&Chord::new(true, true, false, "question")));
        assert_eq!(help.display(), "Ctrl+?", "no phantom Shift in the tooltip");
    }

    /// The frame context menu shows a shortcut by handing GTK an accelerator
    /// string, which only parses with GDK's own spelling of the key name — and
    /// chords store that name lowercased.
    #[test]
    fn chords_render_as_gtk_accelerators() {
        let accel = |text: &str| Chord::parse(text).unwrap().accel();
        assert_eq!(accel("Ctrl+Z").as_deref(), Some("<Control>z"));
        assert_eq!(accel("Ctrl+Shift+Z").as_deref(), Some("<Control><Shift>z"));
        assert_eq!(accel("Ctrl+Alt+R").as_deref(), Some("<Control><Alt>r"));
        assert_eq!(accel("Ctrl+0").as_deref(), Some("<Control>0"));
        assert_eq!(accel("Ctrl+plus").as_deref(), Some("<Control>plus"));
        assert_eq!(accel("Space").as_deref(), Some("space"));
        // Named keys are where the casing matters: GDK knows Delete, not delete.
        assert_eq!(accel("Delete").as_deref(), Some("Delete"));
        assert_eq!(accel("Ctrl+Up").as_deref(), Some("<Control>Up"));
        assert_eq!(accel("Ctrl+Page_Up").as_deref(), Some("<Control>Page_Up"));
        assert_eq!(accel("Ctrl+KP_Add").as_deref(), Some("<Control>KP_Add"));
        // Punctuation: no phantom Shift, the same as the tooltip.
        assert_eq!(accel("Ctrl+?").as_deref(), Some("<Control>question"));
        assert_eq!(
            Chord::new(false, false, false, "nonsense").accel(),
            None,
            "a key GDK cannot name gets no accelerator rather than a bad one"
        );
    }

    #[test]
    fn the_defaults_are_the_shortcuts_that_were_hardcoded() {
        let map = Keymap::default();
        let fires = |ctrl, shift, key| map.actions_for(&Chord::new(ctrl, shift, false, key));
        assert_eq!(fires(true, false, "z"), vec![Undo]);
        assert_eq!(fires(true, true, "z"), vec![Redo]);
        assert_eq!(
            fires(true, false, "y"),
            vec![Redo],
            "a second chord still redoes"
        );
        assert_eq!(fires(false, false, "space"), vec![PlayPause]);
        assert_eq!(fires(false, false, "t"), vec![ToolText]);
        // The clipboard keys everyone else uses, on frames.
        assert_eq!(fires(true, false, "x"), vec![FrameCut]);
        assert_eq!(fires(true, false, "c"), vec![FrameCopy]);
        assert_eq!(fires(true, false, "v"), vec![FramePaste]);
        assert!(fires(false, false, "q").is_empty());
    }

    #[test]
    fn a_rebind_moves_the_tooltip_with_it() {
        let mut map = Keymap::default();
        assert_eq!(map.tip("Undo", Undo), "Undo (Ctrl+Z)");
        map.set(Undo, vec![Chord::parse("Ctrl+Shift+U").unwrap()]);
        assert_eq!(map.tip("Undo", Undo), "Undo (Ctrl+Shift+U)");
        // An action with no binding still gets a tooltip, just no hint.
        map.set(Undo, Vec::new());
        assert_eq!(map.tip("Undo", Undo), "Undo");
    }

    /// Two tools on one key cycle; anything else on one key is a mistake worth
    /// pointing at.
    #[test]
    fn duplicates_are_conflicts_unless_both_sides_are_tools() {
        let mut map = Keymap::default();
        assert!(map.conflicts().is_empty(), "{:?}", map.conflicts());

        map.set(ToolRect, vec![Chord::parse("T").unwrap()]);
        assert_eq!(
            map.actions_for(&Chord::new(false, false, false, "t")),
            vec![ToolText, ToolRect]
        );
        assert!(map.conflicts().is_empty(), "tools may share a key");

        map.set(Export, vec![Chord::parse("Ctrl+Z").unwrap()]);
        let conflicts = map.conflicts();
        assert!(
            conflicts.contains(&Export) && conflicts.contains(&Undo),
            "{conflicts:?}"
        );
    }

    /// F scrolls the strip to the frame on screen, like clicking the frame
    /// readout, and nothing else ships on it.
    #[test]
    fn f_shows_the_frame_on_screen_in_the_timeline() {
        let map = Keymap::default();
        assert_eq!(
            map.actions_for(&Chord::new(false, false, false, "f")),
            vec![RevealFrame]
        );
    }

    /// The canvas modifiers live in the same file as everything else, so a
    /// rebind survives a restart the same way a chord does.
    #[test]
    fn canvas_modifiers_default_to_impastos_and_round_trip() {
        let map = Keymap::default();
        assert_eq!(
            map.mods(Modal::Rotate),
            Mods {
                alt: true,
                ..Default::default()
            }
        );
        assert_eq!(map.mods(Modal::Rotate).display(), "Alt");

        let alt_shift = gdk::ModifierType::ALT_MASK | gdk::ModifierType::SHIFT_MASK;
        assert!(
            map.mods(Modal::Rotate).held(alt_shift),
            "rotate and constrain at once"
        );
        assert!(!map.mods(Modal::Rotate).held(gdk::ModifierType::SHIFT_MASK));
        assert!(!Mods::default().held(alt_shift), "unbound is never held");

        let mut map = Keymap::default();
        map.set_mods(Modal::Rotate, Mods::parse("Ctrl+Shift"));
        let mut reloaded = Keymap::default();
        reloaded.apply(&map.to_text());
        assert_eq!(
            reloaded.mods(Modal::Rotate),
            Mods {
                ctrl: true,
                shift: true,
                alt: false
            }
        );
        assert_eq!(reloaded, map);

        // An empty right side unbinds, and a modal line is not an action line.
        let mut map = Keymap::default();
        map.apply("canvas-rotate =\n");
        assert!(map.mods(Modal::Rotate).is_empty());
    }

    #[test]
    fn the_file_round_trips_and_survives_junk() {
        let mut map = Keymap::default();
        map.set(FrameReverse, vec![Chord::parse("Ctrl+Alt+R").unwrap()]);
        let mut reloaded = Keymap::default();
        reloaded.apply(&map.to_text());
        assert_eq!(reloaded, map);

        let mut map = Keymap::default();
        map.apply("nonsense\n# undo = Ctrl+Q\nnot_an_action = Ctrl+Q\nundo =\n");
        assert!(map.chords(Undo).is_empty(), "an empty right side unbinds");
        assert_eq!(map.chords(Redo).len(), 2, "other actions are untouched");
    }

    fn key(name: &str) -> gdk::Key {
        gdk::Key::from_name(name).expect(name)
    }

    /// A keypress has to come out as the chord the file spells, or a binding
    /// never fires: GDK reports a shifted letter as its capital and a named key
    /// in mixed case, where the stored chord is lowercase.
    #[test]
    fn a_keypress_fires_the_action_its_chord_is_bound_to() {
        use gdk::ModifierType as M;
        let map = Keymap::default();
        let fires = |name: &str, state: M| {
            map.actions_for(&Chord::from_event(key(name), state).expect(name))
        };
        assert_eq!(fires("z", M::CONTROL_MASK), vec![Undo]);
        assert_eq!(
            fires("Z", M::CONTROL_MASK | M::SHIFT_MASK),
            vec![Redo],
            "Shift turns the keyval into a capital, which is still the z key"
        );
        assert_eq!(
            fires("question", M::CONTROL_MASK | M::SHIFT_MASK),
            vec![ShowShortcuts],
            "the Shift that types ? is not part of the chord"
        );
        assert_eq!(fires("space", M::empty()), vec![PlayPause]);
        assert_eq!(fires("Delete", M::empty()), vec![Delete]);
        assert_eq!(fires("Up", M::CONTROL_MASK), vec![StripZoomIn]);
        assert_eq!(fires("g", M::CONTROL_MASK | M::ALT_MASK), vec![ToggleSnap]);
        assert!(
            fires("g", M::CONTROL_MASK).is_empty(),
            "Alt is part of the snap chord"
        );

        // A keypad key a user bound by hand.
        let mut map = Keymap::default();
        map.apply("strip-zoom-in = Ctrl+KP_Add\n");
        let chord = Chord::from_event(key("KP_Add"), M::CONTROL_MASK).unwrap();
        assert_eq!(map.actions_for(&chord), vec![StripZoomIn]);
    }

    /// While a chord is being recorded, the modifiers go down first; binding
    /// one of them as the key would end the recording before the real key is
    /// pressed. Meta is Alt here, as it is to `Mods` and `Chord::parse`: xkb's
    /// `altwin:meta_alt` reports Shift then Alt as `Meta_L`.
    #[test]
    fn a_bare_modifier_press_is_not_a_chord() {
        use gdk::ModifierType as M;
        for name in [
            "Control_L",
            "Control_R",
            "Shift_L",
            "Shift_R",
            "Alt_L",
            "Alt_R",
            "Meta_L",
            "Meta_R",
        ] {
            assert_eq!(
                Chord::from_event(key(name), M::CONTROL_MASK | M::SHIFT_MASK),
                None,
                "{name}"
            );
        }
    }

    /// A press reports the mask from before itself, so the modifier being
    /// pressed has to be added from its name, on top of those already held.
    #[test]
    fn a_modifier_press_reads_as_the_modifiers_now_held() {
        use gdk::ModifierType as M;
        let mods = |ctrl, shift, alt| Mods { ctrl, shift, alt };
        assert_eq!(
            Mods::from_event(key("Alt_L"), M::empty()),
            Some(mods(false, false, true))
        );
        assert_eq!(
            Mods::from_event(key("Shift_R"), M::CONTROL_MASK),
            Some(mods(true, true, false))
        );
        assert_eq!(
            Mods::from_event(key("Meta_L"), M::SHIFT_MASK),
            Some(mods(false, true, true)),
            "Meta is Alt, as it is in the file"
        );
        assert_eq!(
            Mods::from_event(key("Control_R"), M::empty()),
            Some(mods(true, false, false))
        );
        assert_eq!(
            Mods::from_event(key("a"), M::SHIFT_MASK),
            None,
            "a key that is not a modifier is no answer"
        );
    }

    /// The first save lands in a config directory that may not exist yet, and
    /// an unbinding has to survive the reload rather than fall back to the
    /// default it replaced.
    #[test]
    fn a_saved_keymap_loads_back_unchanged() {
        let root = std::env::temp_dir().join(format!("gifkino-keymap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let path = root.join("config/gifkino/keybindings.conf");

        let mut map = Keymap::default();
        map.set(Undo, vec![Chord::parse("Ctrl+Shift+U").unwrap()]);
        map.set(ToggleSnap, Vec::new());
        map.set(
            StripZoomIn,
            vec![
                Chord::parse("Ctrl+KP_Add").unwrap(),
                Chord::parse("Ctrl+Page_Up").unwrap(),
            ],
        );
        map.set_mods(Modal::FromCenter, Mods::default());
        map.save_to(&path);

        let mut loaded = Keymap::default();
        loaded.apply(&std::fs::read_to_string(&path).unwrap());
        assert_eq!(loaded, map);
        assert!(loaded.chords(ToggleSnap).is_empty());

        std::fs::remove_dir_all(&root).unwrap();
    }
}
