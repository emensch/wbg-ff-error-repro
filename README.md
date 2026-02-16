Demonstrates a "disappearing error" issue with wasm-bindgen when running in a firefox web worker. 

Reproduction:
- Run the tests with `wasm-pack test --firefox` (the browser flag isn't actually important here, `--chrome` works as well)
- Open the test page (default http://127.0.0.1:8000) in firefox
- Open the developer console and observe that there is no output after the dashed lines

Sample output in chrome (works as expected):
```
Expected error to be logged between dashed lines:
-----------
Error: new error
  at wasm-bindgen-test:208:25
  at logError (wasm-bindgen-test:665:18)
  at __wbg_Error_8c4e43fe74559d73 (wasm-bindgen-test:207:59)
  at wbg_ff_error_repro-7ed1c41d163f1f20.wasm.wasm_bindgen::__wbindgen_error_new::__wbg_Error_8c4e43fe74559d73::hf823c2695d80c318 externref shim (wasm-bindgen-test_bg.wasm)
  at wbg_ff_error_repro-7ed1c41d163f1f20.wasm.wasm_bindgen::__wbindgen_error_new::ha5edf009dc6e2cf9 (wasm-bindgen-test_bg.wasm)
  at wbg_ff_error_repro-7ed1c41d163f1f20.wasm.wasm_bindgen::JsError::new::hcc13a8ef4df84c90 (wasm-bindgen-test_bg.wasm)
  at wbg_ff_error_repro-7ed1c41d163f1f20.wasm.wbg_ff_error_repro::worker_test::test_error::h9c499dd16ad65da4 (wasm-bindgen-test_bg.wasm)
  at wbg_ff_error_repro-7ed1c41d163f1f20.wasm.core::ops::function::FnOnce::call_once::h9362a58a8f743797 (wasm-bindgen-test_bg.wasm)
  at wbg_ff_error_repro-7ed1c41d163f1f20.wasm.wasm_bindgen_test::__rt::Context::execute_sync::{{closure}}::hae8436e3d4e3fa11 (wasm-bindgen-test_bg.wasm)
  at wbg_ff_error_repro-7ed1c41d163f1f20.wasm.<wasm_bindgen_test::__rt::TestFuture<F> as core::future::future::Future>::poll::{{closure}}::{{closure}}::h0da849e09fa4b9a7 (wasm-bindgen-test_bg.wasm)
-----------
```

Sample output in firefox (broken):
```
Expected error to be logged between dashed lines:
-----------
```