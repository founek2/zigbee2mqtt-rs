// Custom devices (DiY) ti.router — Texas Instruments router
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "ti.router").

device(#{
    zigbee_model: ["ti.router"],
    model: "ti.router",
    vendor: "Custom devices (DiY)",
    description: "Texas Instruments router",
    white_label: [
        #{ vendor: "SONOFF", model: "ZBDongle-P", description: "Sonoff Zigbee 3.0 USB Dongle Plus (CC2652P) with router firmware" },
    ],

    exposes: [
        e::numeric("transmit_power", access::ALL).with_unit("dBm").with_description("Transmit power, supported from firmware 20221102. The max is 20 dBm for CC1352P/CC2652P (default 9 dBm) and 5 dBm for CC2652R/CC2652RB (any higher value is converted to 5 dBm)").with_value_min(-20).with_value_max(20).with_value_step(1),
    ],

    from_zigbee: [#{ cluster: "genBasic", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let result = #{ linkquality: msg.linkquality };
               if msg.data["4919"] != () { result.transmit_power = msg.data["4919"]; }
               result
           } }],
    to_zigbee: [#{ key: ["transmit_power"],
           convert_set: |key, value, meta| #{ actions: [zcl::write("genBasic", 4919, "int8", value)], state: #{ transmit_power: value } },
           convert_get: |key, meta| [zcl::read("genBasic", [0x1337])] }],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 8 }),
        zcl::report("genBasic", "zclVersion", 0, 3600, 0, #{ endpoint: 8 }),
    ],
});
