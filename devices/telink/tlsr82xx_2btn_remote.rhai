// Telink TLSR82xx_2btn_remote — 2 button remote
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TLSR82xx_2btn_remote").

// fzLocal.TLSR82xxAction: the button is the endpoint
fn action() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           if !msg.data.contains("onOff") { return (); }
           let state = if msg.data.onOff == 1 { "on" } else { "off" };
           #{ action: `${state}_${msg.endpoint}` }
       } }
}

device(#{
    fingerprint: [
        #{ model_id: "TLSR82xx", manufacturer_name: "TELINK", app_version: 0, endpoints: [#{ id: 1, profile_id: 260, device_id: 0, input_clusters: [0, 3, 1, 6], output_clusters: [4, 5, 4096] }, #{ id: 2, profile_id: 260, device_id: 0, input_clusters: [0, 3, 6], output_clusters: [] }] },
    ],
    model: "TLSR82xx_2btn_remote",
    vendor: "Telink",
    description: "2 button remote",

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "on_2", "off_2"]),
    ],

    from_zigbee: [action(), fz::battery()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
