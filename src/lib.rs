#[cfg(test)]
mod worker_test {
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_test::wasm_bindgen_test;
    use web_sys::console;

    wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_dedicated_worker);

    #[wasm_bindgen_test]
    fn test_error() {
        let error = JsError::new("new error");

        console::log_1(&"Expected error to be logged between dashed lines:".into());
        console::log_1(&"-----------".into());
        console::log_1(&error.into()); // Nothing is logged and execution seems to halt here
        console::log_1(&"-----------".into());
    }
}
