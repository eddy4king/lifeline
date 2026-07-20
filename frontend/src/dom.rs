use wasm_bindgen::JsCast;
use web_sys::{HtmlInputElement, HtmlSelectElement};

pub fn doc() -> web_sys::Document {
    web_sys::window().unwrap().document().unwrap()
}

pub fn input_val(id: &str) -> String {
    doc()
        .get_element_by_id(id)
        .unwrap_or_else(|| panic!("missing #{}", id))
        .unchecked_into::<HtmlInputElement>()
        .value()
}

pub fn select_val(id: &str) -> String {
    doc()
        .get_element_by_id(id)
        .unwrap_or_else(|| panic!("missing #{}", id))
        .unchecked_into::<HtmlSelectElement>()
        .value()
}

pub fn checked_val(id: &str) -> bool {
    doc()
        .get_element_by_id(id)
        .unwrap()
        .unchecked_into::<HtmlInputElement>()
        .checked()
}

pub fn set_input_val(id: &str, v: &str) {
    if let Some(el) = doc().get_element_by_id(id) {
        el.unchecked_into::<HtmlInputElement>().set_value(v);
    }
}

pub fn alert(msg: &str) {
    let _ = web_sys::window().unwrap().alert_with_message(msg);
}
