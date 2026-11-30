// LELLKI WP33-EU/WP34-EU — Multiprise with 4 AC outlets and 2 USB super charging ports (16A)
// Port of the zigbee-herdsman-converters definition (src/devices/lellki.ts, "WP33-EU/WP34-EU").

device(#{
    zigbee_model: ["JZ-ZB-005", "E220-KR5N0Z0-HA"],
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_air9m6af" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_9djocypn" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_bppxj3sf" },
    ],
    model: "WP33-EU/WP34-EU",
    vendor: "LELLKI",
    description: "Multiprise with 4 AC outlets and 2 USB super charging ports (16A)",

    exposes: [
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    from_zigbee: [tuya::fz_power_on_behavior_2()],
    to_zigbee: [tuya::tz_power_on_behavior_2()],

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4], ["l5", 5]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4", "l5"], power_on_behavior: false }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
