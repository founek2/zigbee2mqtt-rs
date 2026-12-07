// Modern extends local to herdsman's src/devices/gledopto.ts. Scripts use them with
// `import "local";` as `local::configure_read_model_id()`.

// gledoptoConfigureReadModelID: configure reads genBasic modelId (herdsman only logs a mode
// change; a failed read fails the configure). Sent to the first endpoint with genBasic, which is
// `device.endpoints[0]` on these controllers.
fn configure_read_model_id() {
    extend(#{ configure: [zcl::read("genBasic", ["modelId"])] })
}
