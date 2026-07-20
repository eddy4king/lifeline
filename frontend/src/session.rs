use std::cell::RefCell;

// Demo session token, kept in a thread-local so authed requests can attach it.
// Real apps would store this in an HttpOnly cookie / secure storage.
thread_local! {
    static TOKEN: RefCell<String> = RefCell::new(String::new());
}

pub fn set_token(t: String) {
    TOKEN.with(|c| *c.borrow_mut() = t);
}

pub fn get_token() -> String {
    TOKEN.with(|c| c.borrow().clone())
}
