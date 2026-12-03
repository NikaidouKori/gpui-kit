//! Behavior and infrastructure foundations for GPUI applications.
//!
//! Primitives deliberately avoid presentation styles. Layout, positioning,
//! colors, sizing, and motion belong to applications or the
//! `gpui-component` façade.
#![cfg_attr(
    not(all(feature = "code-editor", feature = "html", feature = "widgets")),
    allow(dead_code)
)]

#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;
#[cfg(all(feature = "gpui-fast", test))]
extern crate gpui_fast_platform as gpui_platform;

#[cfg(feature = "widgets")]
mod accordion;
pub mod actions;
#[cfg(feature = "widgets")]
mod alert_dialog;
pub mod animation;
#[doc(hidden)]
pub mod async_util;
mod auto_scroll;
#[cfg(feature = "widgets")]
mod avatar;
#[cfg(feature = "widgets")]
mod button;
#[cfg(feature = "widgets")]
mod calendar;
#[cfg(feature = "widgets")]
mod checkbox;
#[cfg(feature = "widgets")]
mod collapsible;
#[cfg(feature = "widgets")]
mod color_picker;
#[cfg(feature = "widgets")]
mod combobox;
pub mod component_traits;
#[cfg(feature = "widgets")]
mod date_picker;
#[cfg(feature = "widgets")]
mod dialog;
#[cfg(feature = "widgets")]
pub mod dock;
mod element_ext;
mod event;
mod focus_trap;
mod geometry;
mod global_state;
mod history;
#[cfg(feature = "widgets")]
mod hover_card;
mod index_path;
#[cfg(feature = "input")]
pub mod input;
#[cfg(feature = "widgets")]
mod link;
#[cfg(feature = "widgets")]
mod list_settings;
#[cfg(all(target_os = "macos", not(test)))]
mod macos_accessibility;
mod measure;
pub mod motion;
#[cfg(feature = "widgets")]
mod nav_stack;
#[cfg(feature = "input")]
mod number_input;
mod observe;
#[cfg(feature = "widgets")]
mod otp_input;
#[cfg(feature = "widgets")]
mod pagination;
#[cfg(feature = "widgets")]
pub mod plot;
#[cfg(feature = "widgets")]
mod popover;
mod popup;
mod positioner;
#[cfg(feature = "widgets")]
mod progress;
#[cfg(feature = "widgets")]
pub mod questionnaire;
#[cfg(feature = "widgets")]
mod radio;
#[cfg(feature = "widgets")]
mod radio_group;
mod reduce_motion;
#[cfg(feature = "widgets")]
mod resizable;
mod root;
mod scroll_bounce;
mod scrollable_mask;
mod scrollbar;
#[cfg(feature = "widgets")]
mod select;
mod selectable_text;
#[cfg(feature = "widgets")]
mod sheet;
#[cfg(feature = "widgets")]
pub mod slider;
mod state_style;
mod styled;
#[cfg(feature = "widgets")]
mod switch;
#[cfg(feature = "widgets")]
mod table;
#[cfg(feature = "widgets")]
mod tabs;
#[cfg(feature = "text")]
pub mod text;
mod text_boundary;
mod text_selection;
mod theme;
pub mod theme_tokens;
#[cfg(feature = "widgets")]
mod time_field;
#[cfg(feature = "widgets")]
mod toast;
#[cfg(feature = "widgets")]
mod toggle;
#[cfg(feature = "widgets")]
mod toggle_group;
#[cfg(feature = "widgets")]
mod toolbar;
#[cfg(feature = "widgets")]
mod tooltip;
mod touch_selection;
#[cfg(feature = "widgets")]
mod tree;
mod undo_history;
mod virtual_list;

#[cfg(feature = "widgets")]
pub use accordion::{Accordion, AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger};
#[cfg(feature = "widgets")]
pub use alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogBackdrop, AlertDialogCancel, AlertDialogClose,
    AlertDialogDescription, AlertDialogPopup, AlertDialogTitle, AlertDialogTrigger,
};
pub use auto_scroll::AutoScroll;
#[cfg(feature = "widgets")]
pub use avatar::{Avatar, AvatarFallback, AvatarImage};
#[cfg(feature = "widgets")]
pub use button::{Button, ButtonStyles};
#[cfg(feature = "widgets")]
pub use calendar::{
    Calendar, CalendarEvent, CalendarItem, CalendarItemKind, CalendarItemState, CalendarState,
    CalendarView, Date, IntervalMatcher, Matcher, RangeMatcher,
};
#[cfg(feature = "widgets")]
pub use checkbox::{
    Checkbox, CheckboxIndicator, CheckboxIndicatorStyles, CheckboxState, CheckboxStyles,
};
#[cfg(feature = "widgets")]
pub use collapsible::Collapsible;
#[cfg(feature = "widgets")]
pub use color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState, ColorSwatch, HslaSliders};
#[cfg(feature = "widgets")]
pub use combobox::Combobox;
pub use component_traits::FocusableExt;
pub use component_traits::{Disableable, Selectable};
#[cfg(feature = "widgets")]
pub use date_picker::DatePicker;
#[cfg(feature = "widgets")]
pub use dialog::{
    Dialog, DialogBackdrop, DialogChangeReason, DialogClose, DialogDescription, DialogHandle,
    DialogPopup, DialogTitle, DialogTrigger,
};
pub use element_ext::ElementExt;
pub use event::{InteractiveElementExt, OngoingScrollExt};
pub use focus_trap::FocusTrapElement;
#[doc(hidden)]
pub use focus_trap::active_focus_trap;
pub use geometry::*;
pub use global_state::{DeferredPopover, GlobalState};
pub use history::History;
#[cfg(feature = "widgets")]
pub use hover_card::{HoverCard, HoverCardState};
pub use index_path::IndexPath;
#[cfg(feature = "code-editor")]
pub use input::Editor;
#[cfg(feature = "input")]
pub use input::{Input, InputBase, InputStyles, Textarea};
#[cfg(feature = "widgets")]
pub use link::{Link, LinkStyles};
#[cfg(feature = "widgets")]
pub use list_settings::ListSettings;
#[cfg(all(target_os = "macos", not(test)))]
#[doc(hidden)]
pub use macos_accessibility::install_window_hit_test_forwarder;
#[doc(hidden)]
pub use measure::measurement_enabled;
pub use measure::{Measure, measure, measure_if};
pub use motion::{
    Discrete, DiscreteError, Easing, EasingError, Interpolate, IterationCount, Keyframe,
    KeyframeError, Keyframes, LinearStop, MotionPhase, MotionReveal, MotionStatus, MotionTransform,
    MotionValue, PlaybackDirection, Presence, PresencePhase, PresenceSample, Sequence,
    SequenceSample, SequenceStep, SignedDuration, Spring, SpringError, Stagger, StaggerOrigin,
    StepPosition, Timing, TimingSample, Transition, TransitionId, animate_keyframes, spring,
    transition, transition_with_status,
};
#[cfg(feature = "widgets")]
pub use nav_stack::{NavMotion, NavOperation, NavPage, NavStack, NavStackEvent, NavStackState};
#[cfg(feature = "widgets")]
pub use number_input::{Decrement, Increment, NumberInput, NumberInputText};
#[cfg(feature = "input")]
pub use number_input::{NumberInputEvent, NumberStep, StepAction, step_value};
pub use observe::{ObservedElement, TestSupportExt};
#[cfg(feature = "widgets")]
pub use otp_input::{OtpEvent, OtpInput, OtpState};
#[cfg(feature = "widgets")]
pub use pagination::{Pagination, PaginationItem, PaginationState};
#[cfg(feature = "widgets")]
pub use plot::PlotMotion;
#[cfg(feature = "widgets")]
pub use popover::{Popover, PopoverState};
pub use popup::{POPUP_PRIORITY, Popup};
pub use positioner::{Align, Positioner, ResolvedPosition};
#[cfg(feature = "widgets")]
pub use progress::{Progress, ProgressIndicator, ProgressTrack};
#[cfg(feature = "widgets")]
pub use radio::{Radio, RadioStyles};
#[cfg(feature = "widgets")]
pub use radio_group::RadioGroup;
pub use reduce_motion::apply_system_reduce_motion;
#[cfg(feature = "widgets")]
pub use resizable::{
    HandleEdge, ResizablePanel, ResizablePanelEvent, ResizablePanelGroup, ResizableState,
    ResizeHandleContext, ResizeHandleRenderer, ResizeHandleState, h_resizable, resizable_panel,
    v_resizable,
};
#[cfg(feature = "widgets")]
#[doc(hidden)]
pub use resizable::{PANEL_MIN_SIZE, resize_handle};
pub use root::{Root, RootPlugin};
pub use scroll_bounce::{ScrollBounce, ScrollBounceMotion};
pub use scrollable_mask::{RoundedFrameCover, ScrollableMask};
pub use scrollbar::{
    Scrollbar, ScrollbarAxis, ScrollbarEntrance, ScrollbarHandle, ScrollbarMode, ScrollbarMotion,
    ScrollbarStyles, ScrollbarThumbStyle, ScrollbarTrackStyle,
};
#[cfg(feature = "widgets")]
pub use select::Select;
pub use selectable_text::SelectableText;
#[cfg(feature = "widgets")]
pub use sheet::Sheet;
#[cfg(feature = "widgets")]
pub use slider::{Slider, SliderIndicator, SliderThumb, SliderTrack};
pub use state_style::StateStyle;
#[cfg(any(feature = "inspector", debug_assertions))]
pub use styled::styled_ext_reflection_methods;
pub use styled::{RoleOverride, StyledExt, box_shadow, h_flex, v_flex};
#[cfg(feature = "widgets")]
pub use switch::{
    Switch, SwitchStyles, SwitchThumb, SwitchThumbStyles, SwitchTrack, SwitchTrackStyles,
};
#[cfg(feature = "widgets")]
pub use table::{Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow};
#[cfg(feature = "widgets")]
pub use tabs::{Tab, TabStyles, Tabs};
#[cfg(feature = "html")]
pub use text::html;
#[cfg(feature = "text")]
pub use text::{
    InlineElement, InlineRenderContext, MarkdownExtensions, MarkdownNode, MarkdownParseContext,
    MarkdownPlugin, RangeHighlight, RangeHighlightError, RenderedText, SelectionFormat, TableData,
    Text, TextView, TextViewDefaults, TextViewMotion, TextViewPlugin, TextViewState, TextViewStyle,
    markdown, markdown_ast,
};
pub use text_selection::{
    TextSelection, TextSelectionContentKey, TextSelectionCoverage, TextSelectionEndpoint,
    TextSelectionEvent, TextSelectionHandle, TextSelectionLayer, TextSelectionProjection,
    TextSelectionRegistration, TextSelectionRun, TextSelectionScopeId, TextSelectionSnapshot,
    TextSelectionWindowPoints, TouchHandleLayout,
};
#[cfg(feature = "widgets")]
pub use theme::PlotTheme;
pub use theme::{ResizableTheme, ScrollbarTheme, Theme, ThemeAppearance};
pub use theme_tokens::{
    ColorTokens, RadiusTokens, SemanticThemeTokens, ShadowTokens, SpacingTokens, TextStyleToken,
    TypographyTokens,
};
#[cfg(feature = "widgets")]
pub use time_field::{
    HourCycle, TimeField, TimeFieldEvent, TimeFieldSegment, TimeFieldSegmentState, TimeFieldState,
    TimePrecision, TimeSegment,
};
#[cfg(feature = "widgets")]
pub use toast::{
    Toast, ToastAdvance, ToastManager, ToastMotion, ToastOptions, ToastStack, ToastStackState,
    ToastTransitionStatus,
};
#[cfg(feature = "widgets")]
pub use toggle::{Toggle, ToggleStyles};
#[cfg(feature = "widgets")]
pub use toggle_group::ToggleGroup;
#[cfg(feature = "widgets")]
pub use toolbar::{Toolbar, ToolbarGroup};
#[cfg(feature = "widgets")]
pub use tooltip::{
    Tooltip, TooltipDefaults, TooltipOverlay, TooltipPositioner, TooltipRequest, TooltipTransition,
};
pub use touch_selection::{SelectionEdge, TouchHandle, TouchSelectionSnapshot};
#[cfg(feature = "widgets")]
pub use tree::{Tree, TreeEntry, TreeEntryState, TreeEvent, TreeItem, TreeState};
#[cfg(feature = "widgets")]
#[doc(hidden)]
pub use tree::{init as init_tree, key_context as tree_key_context};
pub use undo_history::UndoHistory;
#[doc(hidden)]
pub use virtual_list::virtual_list;
pub use virtual_list::{VirtualList, VirtualListScrollHandle, h_virtual_list, v_virtual_list};

use gpui::App;

/// Returns whether the application is compiled for iOS or Android.
///
/// This is a compile-time platform check, not a screen-size or input-device check.
#[inline]
pub const fn is_mobile() -> bool {
    cfg!(any(target_os = "ios", target_os = "android"))
}

/// Initializes global infrastructure owned by the base layer.
pub fn init(cx: &mut App) {
    let _ = Theme::global_mut(cx);
    GlobalState::init(cx);
    reduce_motion::init(cx);
    #[cfg(feature = "widgets")]
    dialog::init(cx);
    focus_trap::init(cx);
    #[cfg(feature = "widgets")]
    popover::init(cx);
    #[cfg(feature = "widgets")]
    sheet::init(cx);
    #[cfg(feature = "widgets")]
    combobox::init(cx);
    #[cfg(feature = "widgets")]
    color_picker::init(cx);
    #[cfg(feature = "widgets")]
    select::init(cx);
    #[cfg(feature = "widgets")]
    number_input::init(cx);
    #[cfg(feature = "widgets")]
    time_field::init(cx);
    #[cfg(feature = "input")]
    input::init(cx);
    #[cfg(feature = "widgets")]
    tree::init(cx);
    #[cfg(feature = "text")]
    text::init(cx);
    root::init(cx);
}

#[cfg(feature = "test-support")]
pub mod test_support;
