// Novato ZRM01 — Smart relay 1 channel
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZRM01").

device(#{
    fingerprint: [
        #{ model_id: "TS000F", manufacturer_name: "_TZ3218_n0jsuogs" },
    ],
    model: "ZRM01",
    vendor: "Novato",
    description: "Smart relay 1 channel",

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true }),
        enum_lookup(#{ name: "switch_type", lookup: [["momentary", 0], ["toggle", 1], ["state", 2]], cluster: "genOnOff", attribute: #{ id: 32769, type: 48 }, description: "External switch type", manufacturer_code: 4417 }),
    ],
});
