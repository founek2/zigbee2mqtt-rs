// Modern extends local to herdsman's src/devices/gledopto.ts. Scripts use them with
// `import "local";` as `local::configure_read_model_id()`.

// gledoptoConfigureReadModelID: configure reads genBasic modelId (herdsman only logs a mode
// change; a failed read fails the configure). Sent to the first endpoint with genBasic, which is
// `device.endpoints[0]` on these controllers.
fn configure_read_model_id() {
    extend(#{ configure: [zcl::read("genBasic", ["modelId"])] })
}

// gledoptoOnOff: m.onOff without power-on behavior, its `onEvent` replaced by a poll reading
// the on/off state every 5 seconds (these devices don't report; herdsman ignores a failed read).
// The interval has no option. (Named apart from `on_off`, which it calls.)
fn on_off_with_poll(args) {
    [
        on_off(args),
        extend(#{ poll: #{ interval: 5, actions: [zcl::optional(zcl::read("genOnOff", ["onOff"]))] } }),
    ]
}
