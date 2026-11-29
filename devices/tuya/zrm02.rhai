// Novato ZRM02 — Smart relay 2 channel
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZRM02").

device(#{
    fingerprint: [
        #{ model_id: "TS000F", manufacturer_name: "_TZ3218_sgbsg6mr" },
    ],
    model: "ZRM02",
    vendor: "Novato",
    description: "Smart relay 2 channel",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true, endpoints: ["l1", "l2"] }),
        enum_lookup(#{ name: "switch_type", lookup: [["momentary", 0], ["toggle", 1], ["state", 2]], cluster: "genOnOff", attribute: #{ id: 32769, type: 48 }, description: "External switch type (shared between channels)", manufacturer_code: 4417, endpoint_name: "l1" }),
    ],
});
