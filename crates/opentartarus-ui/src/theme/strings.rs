// Existing strings, moved verbatim from the old theme.rs.
pub const BANNER_STARTING: &str = "Starting…";
pub const BANNER_COULD_NOT_START_PREFIX: &str = "OpenTartarus couldn’t start.";
pub const START_REASON_TRAY_DID_NOT_START: &str = "The tray didn’t start.";
pub const BANNER_NO_DEVICE: &str = "No Tartarus found. Unplug it, wait a second, plug it back in.";
pub const BANNER_UNPLUG_AFTER_FIX: &str = "Unplug the Tartarus, wait a second, plug it back in.";
pub const BANNER_SIGN_OUT: &str = "Sign out and sign back in, then open OpenTartarus again.";
pub const BUTTON_FIX_PERMISSIONS: &str = "Fix permissions";
/// "Shipped" is the app's word, not the reader's. The button puts the
/// profile back the way the app wrote it, so it says that.
pub const BUTTON_REVERT: &str = "Reset to original";
pub const BUTTON_RENAME_PROFILE: &str = "Rename";
pub const BUTTON_CANCEL_RENAME_PROFILE: &str = "\u{00d7}";
pub const RENAME_PROFILE_PLACEHOLDER: &str = "Profile name";
pub const BUTTON_NEW_PROFILE: &str = "+ New profile";
pub const NEW_PROFILE_PLACEHOLDER: &str = "Name your profile";
pub const BUTTON_DELETE_PROFILE: &str = "\u{00d7}";
pub const BUTTON_CANCEL_NEW_PROFILE: &str = "\u{00d7}";
pub const BUTTON_RECORD: &str = "Record";
pub const BUTTON_CANCEL: &str = "Cancel";
pub const BUTTON_CLEAR: &str = "Clear";
pub const BUTTON_ADD_STEP: &str = "Add step";
pub const BUTTON_QUIT: &str = "Quit";
pub const COMBO_PLACEHOLDER: &str = "Type a combo";
pub const HOLD_REPEAT_LABEL: &str = "Hold to repeat";
pub const MOUSE_LEFT: &str = "Left";
pub const MOUSE_RIGHT: &str = "Right";
pub const MOUSE_MIDDLE: &str = "Middle";
pub const MOUSE_BACK: &str = "Back";
pub const MOUSE_FORWARD: &str = "Forward";
pub const MOUSE_WHEEL_UP: &str = "Wheel+";
pub const MOUSE_WHEEL_DOWN: &str = "Wheel-";

// New strings for the redesign.
pub const APP_TITLE: &str = "OpenTartarus";
pub const LOGO_GLYPH: &str = "T";
pub const MENU_FIX_DETAIL: &str = "Grant this app access to the keypad";
pub const MENU_QUIT_DETAIL: &str = "Stops remapping and closes the tray";
pub const TAB_KEYS: &str = "Keys";
pub const TAB_LIGHTING: &str = "Lighting";
pub const LABEL_PROFILES: &str = "Profiles";
pub const LABEL_MOUSE: &str = "Mouse";
pub const LABEL_EFFECT: &str = "Effect";
pub const LABEL_BRIGHTNESS: &str = "Brightness";
pub const LABEL_COLOR: &str = "Colour";
pub const LABEL_PRESETS: &str = "Presets";
pub const LABEL_ANIMATION: &str = "Animation";
pub const LABEL_SPEED: &str = "Speed";
pub const ANIMATION_NONE: &str = "still";
pub const ANIMATE_PREVIEW_LABEL: &str = "Animate the picture here";
pub const ANIMATION_PRESS_HINT: &str = "Reacts to the keys you press on the pad.";
pub const HEX_PLACEHOLDER: &str = "Hex, e.g. #FF7C0A";
pub const COPIED_PREFIX: &str = "Copied ";
pub const COPY_HINT_SUFFIX: &str = "  Copy";
pub const LABEL_ROW_COLOR_PREFIX: &str = "Colour of row ";
pub const LABEL_COLUMN_COLOR_PREFIX: &str = "Colour of column ";
pub const LABEL_KEY_COLOR_PREFIX: &str = "Colour of key ";
pub const LABEL_PAINT: &str = "Paint";
pub const PAINT_MODE_ROW: &str = "Row";
pub const PAINT_MODE_COLUMN: &str = "Column";
pub const PAINT_MODE_KEY: &str = "Key";
pub const PAD_HINT_PICK_ROW: &str = "Click a key to give it its own colour.";
pub const PAD_HINT_CUSTOM: &str = "Click a key to pick it.";
pub const PRESETS_NEED_V2_PRO: &str =
    "Presets colour each key on its own, which needs a Tartarus V2 Pro.";
pub const PRESET_GROUP_WOW: &str = "WoW";
pub const PRESET_GROUP_GAMES: &str = "Games";
pub const PRESET_GROUP_AESTHETIC: &str = "Aesthetic";
pub const PRESET_GROUP_FUNCTIONAL: &str = "Functional";
pub const PRESET_SHELF_SAVED: &str = "Mine";
pub const PRESET_CAPTION_SAVED: &str = "Colours you saved, for every profile.";
pub const PRESETS_SAVED_EMPTY: &str =
    "Nothing saved yet. Colour the pad, then save it here to use it again.";
pub const BUTTON_SAVE_PRESET: &str = "+ Save these colours";
pub const SAVE_PRESET_PLACEHOLDER: &str = "Name these colours";
pub const BUTTON_CANCEL_SAVE_PRESET: &str = "\u{00d7}";
pub const BUTTON_DELETE_PRESET: &str = "\u{00d7}";
pub const PRESET_CAPTION_WOW: &str = "Every class, a different colour on each row.";
pub const PRESET_CAPTION_GAMES: &str = "A look for each game the app ships with.";
pub const PRESET_CAPTION_AESTHETIC: &str = "Gradients, just for the look.";
pub const PRESET_CAPTION_FUNCTIONAL: &str = "Light keys by what the layouts put on them.";
pub const LABEL_SENDS: &str = "Sends";
pub const LABEL_MACRO: &str = "Macro";
pub const BUTTON_RECORD_KEY: &str = "Record a key";
pub const BUTTON_CLEAR_BINDING: &str = "Clear this binding";
pub const BUTTON_DELETE_STEP: &str = "\u{00d7}";
pub const EMPTY_STATE_TITLE: &str = "No key selected";
pub const EMPTY_STATE_BODY: &str = "Click a key on the pad to change what it sends.";
pub const KEYPAD_HINT: &str = "Click any key to change what it sends.";
pub const DEVICE_CONNECTED_V2: &str = "Tartarus V2 connected";
pub const DEVICE_CONNECTED_PRO: &str = "Tartarus Pro connected";
pub const DEVICE_CONNECTED_V2_PRO: &str = "Tartarus V2 Pro connected";
pub const DEVICE_NOT_CONNECTED: &str = "No device";
pub const STATUS_APPLIED_SUFFIX: &str = " applied";
pub const STATUS_READY: &str = "Ready";
pub const STATUS_LIGHTING_SAVED: &str = "Lighting saved";
pub const UNBOUND_PLACEHOLDER: &str = "\u{2014}";
pub const MACRO_STEP_PREFIX: &str = "Step ";
pub const MACRO_DELAY_PLACEHOLDER: &str = "ms";
pub const THUMB_CENTER_LABEL: &str = "thumb";
pub const WHEEL_UP_GLYPH: &str = "\u{25b2}";
pub const WHEEL_CLICK_GLYPH: &str = "\u{25cf}";
pub const WHEEL_DOWN_GLYPH: &str = "\u{25bc}";
pub const MODE_LABEL: &str = "Mode";
/// The thumbstick's click, drawn in the middle of the stick cells.
pub const STICK_CLICK_GLYPH: &str = "\u{25CF}";
pub const LABEL_SWITCH_PROFILE: &str = "Switch profile";
pub const CHIP_NEXT_PROFILE: &str = "Next profile";
pub const PROFILE_PICK_PLACEHOLDER: &str = "Jump to\u{2026}";
pub const READOUT_SWITCH_PREFIX: &str = "Switch to ";
pub const READOUT_NEXT_PROFILE: &str = "Next profile";
pub const LABEL_SETUP_NOTE: &str = "Set up in the game";
pub const LABEL_HELD_KEYS: &str = "Held keys";
pub const LABEL_THUMBSTICK: &str = "Thumbstick";
pub const LABEL_STICK_ROTATION: &str = "Rotation (all profiles)";
pub const STICK_MODE_KEYS8: &str = "Keys, 8 directions";
pub const STICK_MODE_KEYS4: &str = "Keys, 4 directions";
pub const STICK_MODE_ANALOG_LEFT: &str = "Analog: left stick";
pub const STICK_MODE_ANALOG_RIGHT: &str = "Analog: right stick";
pub const STICK_ANALOG_HINT: &str = "Games see a controller stick. Bound directions are ignored.";
/// The V2 Pro's Hypershift key, as its cap reads on the keypad.
pub const HYPERSHIFT_GLYPH: &str = "Hyper";
pub const LAYER_BASE: &str = "Normal";
pub const LAYER_HYPERSHIFT: &str = "Hypershift";
pub const HYPERSHIFT_LAYER_HINT: &str =
    "What keys send while Hypershift is held. A key left empty sends its normal binding.";
pub const HYPERSHIFT_KEY_HINT: &str =
    "Unbound, hold it to use the Hypershift layer. Bind it to use it as a normal key.";
pub const HYPERSHIFT_KEY_BOUND_HINT: &str =
    "Bound, it is a normal key and the Hypershift layer is off. Clear it to use the layer.";
pub const HELD_SHIFT: &str = "Shift";
pub const HELD_CTRL: &str = "Ctrl";
pub const HELD_ALT: &str = "Alt";
pub const HELD_SUPER: &str = "Super";
pub const HELD_SHIFT_RIGHT: &str = "Shift R";
pub const HELD_CTRL_RIGHT: &str = "Ctrl R";
pub const HELD_ALT_RIGHT: &str = "Alt R";
pub const HELD_SUPER_RIGHT: &str = "Super R";
/// The eight combination toggles. They name the side on both hands, because
/// choosing a side is the point of them, and each one leads with a `+`:
/// a toggle adds to the key, where a held-key chip above replaces it. The
/// two rows sit together, so they must never read the same.
pub const LABEL_COMBO_MODIFIERS: &str = "Combination modifiers";
pub const MOD_CTRL_LEFT: &str = "+Ctrl L";
pub const MOD_ALT_LEFT: &str = "+Alt L";
pub const MOD_SHIFT_LEFT: &str = "+Shift L";
pub const MOD_SUPER_LEFT: &str = "+Super L";
pub const MOD_CTRL_RIGHT: &str = "+Ctrl R";
pub const MOD_ALT_RIGHT: &str = "+Alt R";
pub const MOD_SHIFT_RIGHT: &str = "+Shift R";
pub const MOD_SUPER_RIGHT: &str = "+Super R";
pub const COMBO_MODIFIERS_HINT: &str =
    "Pick a key first. These add a modifier to it without replacing it.";
pub const AUTOMATION_WARNING: &str = "Many games ban more than one action per key press. Check the game's rules before using this in play.";

/// The release notice. It names the new version and leaves the reader in
/// charge: nothing downloads or installs itself.
pub const UPDATE_NOTICE_PREFIX: &str = "Version ";
pub const UPDATE_NOTICE_SUFFIX: &str = " is out.";
pub const BUTTON_OPEN_RELEASES: &str = "What's new";
pub const BUTTON_DISMISS_UPDATE: &str = "Not now";
