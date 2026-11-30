// Vesternet VES-ZB-SWI-005 — Zigbee switch
// Port of the zigbee-herdsman-converters definition (src/devices/vesternet.ts, "VES-ZB-SWI-005").

device(#{
    fingerprint: [
        #{ model_id: "HK-SL-RELAY-A", sw_build_id: "2.5.3_r47" },
        #{ model_id: "HK-SL-RELAY-A", sw_build_id: "2.9.2_r54" },
    ],
    model: "VES-ZB-SWI-005",
    vendor: "Vesternet",
    description: "Zigbee switch",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9100A-S" },
    ],

    exposes: [
        e::switch_(),
        e::enum_("power_on_behavior", access::ALL, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    from_zigbee: [fz::on_off(), fz::power_on_behavior()],
    to_zigbee: [tz::on_off(), tz::power_on_behavior()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
