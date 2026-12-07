// Converters local to herdsman's src/devices/custom_devices_diy.ts (`fzLocal`) that several
// definitions share. Scripts use them with `import "local";` as `local::fz_dnckat_s00x_buttons()`.

// fzLocal.DNCKAT_S00X_buttons: `release` for onOff 1, `hold` otherwise, per endpoint
fn fz_dnckat_s00x_buttons() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| #{ action: postfix_with_endpoint_name(if msg.data.onOff == 1 { "release" } else { "hold" }, msg, meta) } }
}
