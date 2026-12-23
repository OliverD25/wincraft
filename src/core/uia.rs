//! The UI Automation client calls WinCraft makes. windows-sys has no COM
//! wrappers, so the interfaces are hand-declared vtables, with small readers
//! over them. The taskbar button lookup and the thumbnail probe use them.
//!
//! Every call here crosses into the process that draws the element, so a
//! caller asks from a thread of its own that started COM itself (see
//! [`com::joined_apartment`]).

use std::ffi::c_void;

use windows_sys::core::{IUnknown_Vtbl, BOOL, BSTR, GUID, HRESULT};
use windows_sys::Win32::Foundation::{SysAllocString, SysFreeString, HWND, POINT, RECT};
use windows_sys::Win32::System::Com::CLSCTX_INPROC_SERVER;

use crate::core::com::{self, ComPtr};

const CLSID_CUI_AUTOMATION: GUID = GUID::from_u128(0xff48dba4_60ef_4201_aa87_54103eef594e);
const IID_IUI_AUTOMATION: GUID = GUID::from_u128(0x30cbe57d_d9d0_452a_ab13_7ac5ac4825ee);

// Slot orders follow UIAutomationClient.h (Windows SDK 10.0.26100.0).

#[repr(C)]
struct IUIAutomationVtbl {
    _base: IUnknown_Vtbl,
    _compare_elements: unsafe extern "system" fn(),
    _compare_runtime_ids: unsafe extern "system" fn(),
    _get_root_element: unsafe extern "system" fn(),
    element_from_handle:
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT,
    element_from_point: unsafe extern "system" fn(*mut c_void, POINT, *mut *mut c_void) -> HRESULT,
    get_focused_element: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
    _get_root_element_build_cache: unsafe extern "system" fn(),
    _element_from_handle_build_cache: unsafe extern "system" fn(),
    _element_from_point_build_cache: unsafe extern "system" fn(),
    _get_focused_element_build_cache: unsafe extern "system" fn(),
    _create_tree_walker: unsafe extern "system" fn(),
    _get_control_view_walker: unsafe extern "system" fn(),
    _get_content_view_walker: unsafe extern "system" fn(),
    get_raw_view_walker: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
    _get_raw_view_condition: unsafe extern "system" fn(),
    _get_control_view_condition: unsafe extern "system" fn(),
    _get_content_view_condition: unsafe extern "system" fn(),
    _create_cache_request: unsafe extern "system" fn(),
    _create_true_condition: unsafe extern "system" fn(),
    _create_false_condition: unsafe extern "system" fn(),
    create_property_condition:
        unsafe extern "system" fn(*mut c_void, i32, Variant, *mut *mut c_void) -> HRESULT,
    _create_property_condition_ex: unsafe extern "system" fn(),
    create_and_condition: unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *mut *mut c_void,
    ) -> HRESULT,
}

/// A VARIANT, as far as the two kinds of value used here need it: a string
/// (`VT_BSTR`) or a 32-bit number (`VT_I4`). It is 24 bytes, as on x64.
#[repr(C)]
struct Variant {
    vt: u16,
    _reserved: [u16; 3],
    value: [u64; 2],
}

const VT_I4: u16 = 3;
const VT_BSTR: u16 = 8;
const PROPERTY_CONTROL_TYPE: i32 = 30003;
const PROPERTY_NAME: i32 = 30005;
/// `TreeScope_Descendants`.
const SCOPE_DESCENDANTS: i32 = 4;

type WalkStep = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT;

#[repr(C)]
struct IUIAutomationTreeWalkerVtbl {
    _base: IUnknown_Vtbl,
    get_parent_element: WalkStep,
    get_first_child_element: WalkStep,
    _get_last_child_element: WalkStep,
    get_next_sibling_element: WalkStep,
}

const IID_IUI_AUTOMATION_INVOKE_PATTERN: GUID =
    GUID::from_u128(0xfb377fbe_8ea6_46d5_9c73_6499642d3059);
const UIA_INVOKE_PATTERN_ID: i32 = 10000;

/// Control type ids of UIAutomationClient.h.
pub const CONTROL_BUTTON: i32 = 50000;
pub const CONTROL_GROUP: i32 = 50026;
pub const CONTROL_EDIT: i32 = 50004;
pub const CONTROL_MENU_ITEM: i32 = 50011;
pub const CONTROL_RADIO: i32 = 50013;
pub const CONTROL_TAB_ITEM: i32 = 50019;
pub const CONTROL_DOCUMENT: i32 = 50030;
pub const CONTROL_PANE: i32 = 50033;

const IID_SELECTION_ITEM: GUID = GUID::from_u128(0xa8efa66a_0fda_421a_9194_38021f3578ea);
const PATTERN_SELECTION_ITEM: i32 = 10010;

#[repr(C)]
struct SelectionItemVtbl {
    _base: IUnknown_Vtbl,
    select: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    _add_to_selection: unsafe extern "system" fn(),
    _remove_from_selection: unsafe extern "system" fn(),
    is_selected: unsafe extern "system" fn(*mut c_void, *mut BOOL) -> HRESULT,
}

const IID_EXPAND_COLLAPSE: GUID = GUID::from_u128(0x619be086_1f4e_4ee4_bafa_210128738730);
const IID_VALUE: GUID = GUID::from_u128(0xa94cd8b1_0844_4cd6_9d2d_640537ab39e9);
const PATTERN_VALUE: i32 = 10002;
const PATTERN_EXPAND_COLLAPSE: i32 = 10005;

#[repr(C)]
struct ExpandCollapseVtbl {
    _base: IUnknown_Vtbl,
    expand: unsafe extern "system" fn(*mut c_void) -> HRESULT,
}

#[repr(C)]
struct ValueVtbl {
    _base: IUnknown_Vtbl,
    set_value: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
    get_current_value: BstrGetter,
}

#[repr(C)]
struct ElementArrayVtbl {
    _base: IUnknown_Vtbl,
    get_length: unsafe extern "system" fn(*mut c_void, *mut i32) -> HRESULT,
    get_element: unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> HRESULT,
}

#[repr(C)]
struct IUIAutomationInvokePatternVtbl {
    _base: IUnknown_Vtbl,
    invoke: unsafe extern "system" fn(*mut c_void) -> HRESULT,
}

type BstrGetter = unsafe extern "system" fn(*mut c_void, *mut BSTR) -> HRESULT;

#[repr(C)]
struct IUIAutomationElementVtbl {
    _base: IUnknown_Vtbl,
    set_focus: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    _get_runtime_id: unsafe extern "system" fn(),
    find_first:
        unsafe extern "system" fn(*mut c_void, i32, *mut c_void, *mut *mut c_void) -> HRESULT,
    find_all: unsafe extern "system" fn(*mut c_void, i32, *mut c_void, *mut *mut c_void) -> HRESULT,
    _find_first_build_cache: unsafe extern "system" fn(),
    _find_all_build_cache: unsafe extern "system" fn(),
    _build_updated_cache: unsafe extern "system" fn(),
    _get_current_property_value: unsafe extern "system" fn(),
    _get_current_property_value_ex: unsafe extern "system" fn(),
    _get_cached_property_value: unsafe extern "system" fn(),
    _get_cached_property_value_ex: unsafe extern "system" fn(),
    _get_current_pattern_as: unsafe extern "system" fn(),
    _get_cached_pattern_as: unsafe extern "system" fn(),
    get_current_pattern: unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> HRESULT,
    _get_cached_pattern: unsafe extern "system" fn(),
    _get_cached_parent: unsafe extern "system" fn(),
    _get_cached_children: unsafe extern "system" fn(),
    _get_current_process_id: unsafe extern "system" fn(),
    get_current_control_type: unsafe extern "system" fn(*mut c_void, *mut i32) -> HRESULT,
    _get_current_localized_control_type: unsafe extern "system" fn(),
    get_current_name: BstrGetter,
    _get_current_accelerator_key: unsafe extern "system" fn(),
    _get_current_access_key: unsafe extern "system" fn(),
    get_current_has_keyboard_focus: unsafe extern "system" fn(*mut c_void, *mut BOOL) -> HRESULT,
    _get_current_is_keyboard_focusable: unsafe extern "system" fn(),
    _get_current_is_enabled: unsafe extern "system" fn(),
    get_current_automation_id: BstrGetter,
    get_current_class_name: BstrGetter,
    _get_current_help_text: unsafe extern "system" fn(),
    _get_current_culture: unsafe extern "system" fn(),
    _get_current_is_control_element: unsafe extern "system" fn(),
    _get_current_is_content_element: unsafe extern "system" fn(),
    _get_current_is_password: unsafe extern "system" fn(),
    get_current_native_window_handle:
        unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
    _get_current_item_type: unsafe extern "system" fn(),
    get_current_is_offscreen: unsafe extern "system" fn(*mut c_void, *mut BOOL) -> HRESULT,
    _get_current_orientation: unsafe extern "system" fn(),
    _get_current_framework_id: unsafe extern "system" fn(),
    _get_current_is_required_for_form: unsafe extern "system" fn(),
    _get_current_item_status: unsafe extern "system" fn(),
    get_current_bounding_rectangle: unsafe extern "system" fn(*mut c_void, *mut RECT) -> HRESULT,
}

/// The UI Automation client object, with the raw view walker, which shows
/// every element, not only the ones a screen reader would read.
pub struct Automation {
    automation: ComPtr,
    walker: ComPtr,
}

impl Automation {
    pub fn new() -> Result<Self, String> {
        let automation = ComPtr::create(
            &CLSID_CUI_AUTOMATION,
            &IID_IUI_AUTOMATION,
            CLSCTX_INPROC_SERVER,
        )
        .map_err(|hr| format!("UI Automation is unavailable ({})", com::hex(hr)))?;
        let mut raw = std::ptr::null_mut();
        let hr = unsafe {
            (automation.vtable::<IUIAutomationVtbl>().get_raw_view_walker)(
                automation.as_raw(),
                &mut raw,
            )
        };
        let walker =
            taken(hr, raw).ok_or_else(|| format!("RawViewWalker failed ({})", com::hex(hr)))?;
        Ok(Self { automation, walker })
    }

    pub fn element_from_point(&self, x: i32, y: i32) -> Result<ComPtr, String> {
        let mut raw = std::ptr::null_mut();
        let hr = unsafe {
            (self.vtable().element_from_point)(self.automation.as_raw(), POINT { x, y }, &mut raw)
        };
        taken(hr, raw).ok_or_else(|| format!("ElementFromPoint failed ({})", com::hex(hr)))
    }

    fn property_condition(&self, property: i32, value: Variant) -> Option<ComPtr> {
        let mut raw = std::ptr::null_mut();
        let hr = unsafe {
            (self.vtable().create_property_condition)(
                self.automation.as_raw(),
                property,
                value,
                &mut raw,
            )
        };
        taken(hr, raw)
    }

    /// The condition "exactly this name", and this control type when given.
    fn name_condition(&self, name: &str, control_type: Option<i32>) -> Option<ComPtr> {
        let mut wide: Vec<u16> = name.encode_utf16().collect();
        wide.push(0);
        let bstr = unsafe { SysAllocString(wide.as_ptr()) };
        if bstr.is_null() {
            return None;
        }
        let by_name = self.property_condition(
            PROPERTY_NAME,
            Variant {
                vt: VT_BSTR,
                _reserved: [0; 3],
                value: [bstr as usize as u64, 0],
            },
        );
        unsafe { SysFreeString(bstr) };
        let by_name = by_name?;
        let Some(kind) = control_type else {
            return Some(by_name);
        };
        let by_type = self.type_condition(kind)?;
        let mut raw = std::ptr::null_mut();
        let hr = unsafe {
            (self.vtable().create_and_condition)(
                self.automation.as_raw(),
                by_name.as_raw(),
                by_type.as_raw(),
                &mut raw,
            )
        };
        taken(hr, raw)
    }

    fn type_condition(&self, kind: i32) -> Option<ComPtr> {
        self.property_condition(
            PROPERTY_CONTROL_TYPE,
            Variant {
                vt: VT_I4,
                _reserved: [0; 3],
                value: [u64::from(kind as u32), 0],
            },
        )
    }

    /// The first descendant of `root` with exactly this name (and, when
    /// given, this control type), found by the app that draws the elements,
    /// so the walk does not cross processes once per element.
    pub fn find_first(
        &self,
        root: &ComPtr,
        name: &str,
        control_type: Option<i32>,
    ) -> Option<ComPtr> {
        let condition = self.name_condition(name, control_type)?;
        let mut found = std::ptr::null_mut();
        let hr = unsafe {
            (element_vtable(root).find_first)(
                root.as_raw(),
                SCOPE_DESCENDANTS,
                condition.as_raw(),
                &mut found,
            )
        };
        taken(hr, found)
    }

    /// Every descendant of `root` with exactly this name (and type), found
    /// by the app that draws them, in reading order.
    pub fn find_all(&self, root: &ComPtr, name: &str, control_type: Option<i32>) -> Vec<ComPtr> {
        self.find_where(root, self.name_condition(name, control_type))
    }

    /// Every descendant of `root` of this type, whatever its name.
    pub fn find_type(&self, root: &ComPtr, control_type: i32) -> Vec<ComPtr> {
        self.find_where(root, self.type_condition(control_type))
    }

    fn find_where(&self, root: &ComPtr, condition: Option<ComPtr>) -> Vec<ComPtr> {
        let Some(condition) = condition else {
            return Vec::new();
        };
        let mut raw = std::ptr::null_mut();
        let hr = unsafe {
            (element_vtable(root).find_all)(
                root.as_raw(),
                SCOPE_DESCENDANTS,
                condition.as_raw(),
                &mut raw,
            )
        };
        let Some(array) = taken(hr, raw) else {
            return Vec::new();
        };
        let table = unsafe { array.vtable::<ElementArrayVtbl>() };
        let mut length = 0;
        if !com::ok(unsafe { (table.get_length)(array.as_raw(), &mut length) }) {
            return Vec::new();
        }
        (0..length)
            .filter_map(|at| {
                let mut element = std::ptr::null_mut();
                let hr = unsafe { (table.get_element)(array.as_raw(), at, &mut element) };
                taken(hr, element)
            })
            .collect()
    }

    pub fn element_from_handle(&self, hwnd: HWND) -> Result<ComPtr, String> {
        let mut raw = std::ptr::null_mut();
        let hr = unsafe {
            (self.vtable().element_from_handle)(self.automation.as_raw(), hwnd, &mut raw)
        };
        taken(hr, raw).ok_or_else(|| format!("ElementFromHandle failed ({})", com::hex(hr)))
    }

    /// The element that has the keyboard focus now.
    pub fn focused_element(&self) -> Option<ComPtr> {
        let mut raw = std::ptr::null_mut();
        let hr = unsafe { (self.vtable().get_focused_element)(self.automation.as_raw(), &mut raw) };
        taken(hr, raw)
    }

    pub fn parent(&self, element: &ComPtr) -> Option<ComPtr> {
        self.step(element, self.walker_vtable().get_parent_element)
    }

    pub fn first_child(&self, element: &ComPtr) -> Option<ComPtr> {
        self.step(element, self.walker_vtable().get_first_child_element)
    }

    pub fn next_sibling(&self, element: &ComPtr) -> Option<ComPtr> {
        self.step(element, self.walker_vtable().get_next_sibling_element)
    }

    fn step(&self, element: &ComPtr, how: WalkStep) -> Option<ComPtr> {
        let mut raw = std::ptr::null_mut();
        let hr = unsafe { how(self.walker.as_raw(), element.as_raw(), &mut raw) };
        taken(hr, raw)
    }

    fn vtable(&self) -> &IUIAutomationVtbl {
        unsafe { self.automation.vtable::<IUIAutomationVtbl>() }
    }

    fn walker_vtable(&self) -> &IUIAutomationTreeWalkerVtbl {
        unsafe { self.walker.vtable::<IUIAutomationTreeWalkerVtbl>() }
    }
}

fn taken(hr: HRESULT, raw: *mut c_void) -> Option<ComPtr> {
    com::ok(hr).then(|| ComPtr::from_raw(raw)).flatten()
}

fn element_vtable(element: &ComPtr) -> &IUIAutomationElementVtbl {
    unsafe { element.vtable::<IUIAutomationElementVtbl>() }
}

fn bstr_property(element: &ComPtr, getter: BstrGetter) -> Option<String> {
    let mut value: BSTR = std::ptr::null();
    let hr = unsafe { getter(element.as_raw(), &mut value) };
    let text = unsafe { com::take_bstr(value) };
    com::ok(hr).then_some(text).flatten()
}

/// The name a screen reader reads for the element: for a button, its text.
pub fn name(element: &ComPtr) -> Option<String> {
    bstr_property(element, element_vtable(element).get_current_name)
}

/// The control type id (`CONTROL_BUTTON`, `CONTROL_GROUP`, ...).
pub fn control_type(element: &ComPtr) -> Option<i32> {
    let mut kind = 0;
    let hr =
        unsafe { (element_vtable(element).get_current_control_type)(element.as_raw(), &mut kind) };
    com::ok(hr).then_some(kind)
}

/// Presses the element through its Invoke pattern, as a screen reader
/// would. Fails when the element cannot be invoked.
pub fn invoke(element: &ComPtr) -> Result<(), String> {
    let mut raw = std::ptr::null_mut();
    let hr = unsafe {
        (element_vtable(element).get_current_pattern)(
            element.as_raw(),
            UIA_INVOKE_PATTERN_ID,
            &mut raw,
        )
    };
    let unknown = taken(hr, raw)
        .ok_or_else(|| format!("the element has no Invoke pattern ({})", com::hex(hr)))?;
    let pattern = unknown
        .query(&IID_IUI_AUTOMATION_INVOKE_PATTERN)
        .ok_or_else(|| "the Invoke pattern could not be used".to_string())?;
    let hr =
        unsafe { (pattern.vtable::<IUIAutomationInvokePatternVtbl>().invoke)(pattern.as_raw()) };
    com::check(hr).map_err(|hr| format!("Invoke failed ({})", com::hex(hr)))
}

fn pattern(element: &ComPtr, id: i32, iid: &GUID) -> Result<ComPtr, String> {
    let mut raw = std::ptr::null_mut();
    let hr =
        unsafe { (element_vtable(element).get_current_pattern)(element.as_raw(), id, &mut raw) };
    taken(hr, raw)
        .and_then(|unknown| unknown.query(iid))
        .ok_or_else(|| format!("the element lacks pattern {id} ({})", com::hex(hr)))
}

/// Whether a radio button (or other selectable element) is selected; None
/// when it has no SelectionItem pattern.
pub fn is_selected(element: &ComPtr) -> Option<bool> {
    let pattern = pattern(element, PATTERN_SELECTION_ITEM, &IID_SELECTION_ITEM).ok()?;
    let mut value: BOOL = 0;
    let hr = unsafe {
        (pattern.vtable::<SelectionItemVtbl>().is_selected)(pattern.as_raw(), &mut value)
    };
    com::ok(hr).then_some(value != 0)
}

/// Selects the element through its SelectionItem pattern: a tab is then the
/// one that shows.
pub fn select(element: &ComPtr) -> Result<(), String> {
    let pattern = pattern(element, PATTERN_SELECTION_ITEM, &IID_SELECTION_ITEM)?;
    let hr = unsafe { (pattern.vtable::<SelectionItemVtbl>().select)(pattern.as_raw()) };
    com::check(hr).map_err(|hr| format!("Select failed ({})", com::hex(hr)))
}

/// Gives the element the keyboard focus.
pub fn set_focus(element: &ComPtr) -> Result<(), String> {
    let hr = unsafe { (element_vtable(element).set_focus)(element.as_raw()) };
    com::check(hr).map_err(|hr| format!("SetFocus failed ({})", com::hex(hr)))
}

pub fn expand(element: &ComPtr) -> Result<(), String> {
    let pattern = pattern(element, PATTERN_EXPAND_COLLAPSE, &IID_EXPAND_COLLAPSE)?;
    let hr = unsafe { (pattern.vtable::<ExpandCollapseVtbl>().expand)(pattern.as_raw()) };
    com::check(hr).map_err(|hr| format!("Expand failed ({})", com::hex(hr)))
}

/// Whether the element has the keyboard focus; None when it cannot say.
pub fn has_focus(element: &ComPtr) -> Option<bool> {
    let mut value: BOOL = 0;
    let hr = unsafe {
        (element_vtable(element).get_current_has_keyboard_focus)(element.as_raw(), &mut value)
    };
    com::ok(hr).then_some(value != 0)
}

/// The text of an edit field, through its Value pattern.
pub fn value(element: &ComPtr) -> Option<String> {
    let pattern = pattern(element, PATTERN_VALUE, &IID_VALUE).ok()?;
    bstr_property(
        &pattern,
        unsafe { pattern.vtable::<ValueVtbl>() }.get_current_value,
    )
}

/// Sets the text of an edit field through its Value pattern.
pub fn set_value(element: &ComPtr, text: &str) -> Result<(), String> {
    let pattern = pattern(element, PATTERN_VALUE, &IID_VALUE)?;
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    // SetValue takes a BSTR, which carries its length in front of the text.
    let bstr = unsafe { SysAllocString(wide.as_ptr()) };
    if bstr.is_null() {
        return Err("no memory for the text".to_string());
    }
    let hr = unsafe { (pattern.vtable::<ValueVtbl>().set_value)(pattern.as_raw(), bstr) };
    unsafe { SysFreeString(bstr) };
    com::check(hr).map_err(|hr| format!("SetValue failed ({})", com::hex(hr)))
}

pub fn class_name(element: &ComPtr) -> Option<String> {
    bstr_property(element, element_vtable(element).get_current_class_name)
}

pub fn automation_id(element: &ComPtr) -> Option<String> {
    bstr_property(element, element_vtable(element).get_current_automation_id)
}

/// Left, top, right, bottom in physical screen pixels.
pub fn bounding_rect(element: &ComPtr) -> Option<[i32; 4]> {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let hr = unsafe {
        (element_vtable(element).get_current_bounding_rectangle)(element.as_raw(), &mut rect)
    };
    com::ok(hr).then_some([rect.left, rect.top, rect.right, rect.bottom])
}

pub fn is_offscreen(element: &ComPtr) -> Option<bool> {
    let mut value: BOOL = 0;
    let hr =
        unsafe { (element_vtable(element).get_current_is_offscreen)(element.as_raw(), &mut value) };
    com::ok(hr).then_some(value != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_created_on_a_thread_without_com() {
        let result = std::thread::spawn(|| Automation::new().err())
            .join()
            .unwrap();
        assert!(result.is_some_and(|reason| reason.contains("unavailable")));
    }

    /// The name Windows has for an interface id; None for an unknown one.
    fn interface_name(id: &GUID) -> Option<String> {
        use windows_sys::Win32::System::Registry::{
            RegGetValueW, HKEY_CLASSES_ROOT, RRF_RT_REG_SZ,
        };
        let (d, tail) = (id.data4, &id.data4[2..]);
        let tail: String = tail.iter().map(|byte| format!("{byte:02X}")).collect();
        let key = crate::core::wide(&format!(
            "Interface\\{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{tail}}}",
            id.data1, id.data2, id.data3, d[0], d[1]
        ));
        let mut text = [0u16; 128];
        let mut bytes = std::mem::size_of_val(&text) as u32;
        let error = unsafe {
            RegGetValueW(
                HKEY_CLASSES_ROOT,
                key.as_ptr(),
                std::ptr::null(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                text.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        let end = text.iter().position(|unit| *unit == 0)?;
        (error == 0).then(|| String::from_utf16_lossy(&text[..end]))
    }

    /// A wrong digit in the SelectionItem id went unseen: every element then
    /// looked as if it could not be selected.
    #[test]
    fn windows_knows_each_interface_by_the_id_used_here() {
        for (id, name) in [
            (IID_IUI_AUTOMATION, "IUIAutomation"),
            (
                IID_IUI_AUTOMATION_INVOKE_PATTERN,
                "IUIAutomationInvokePattern",
            ),
            (IID_SELECTION_ITEM, "IUIAutomationSelectionItemPattern"),
            (IID_EXPAND_COLLAPSE, "IUIAutomationExpandCollapsePattern"),
            (IID_VALUE, "IUIAutomationValuePattern"),
        ] {
            assert_eq!(interface_name(&id).as_deref(), Some(name));
        }
    }
}
