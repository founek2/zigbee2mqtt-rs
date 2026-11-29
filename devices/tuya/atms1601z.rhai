// Tuya ATMS1601Z — Din smart relay (without power monitoring)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ATMS1601Z").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_7issjl2q" },
        #{ model_id: "TS0011", manufacturer_name: "_TZ3000_gzvniqjb" },
    ],
    model: "ATMS1601Z",
    vendor: "Tuya",
    description: "Din smart relay (without power monitoring)",
    white_label: [
        #{ vendor: "Tongou", model: "TO-Q-SY1-ZT", description: "Din smart relay (without power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_gzvniqjb" }] },
    ],

    exposes: [
        e::switch_(),
        e::enum_("power_outage_memory", access::ALL, ["on", "off", "restore"]).with_description("Recover state after power outage"),
        e::enum_("indicator_mode", access::STATE_SET, ["off", "on_off", "off_on"]).with_description("Relay LED indicator mode"),
    ],

    from_zigbee: [fz::on_off(), tuya::fz_power_outage_memory(), tuya::fz_relay_din_led_indicator()],
    to_zigbee: [tz::on_off(), tuya::tz_power_on_behavior_1(), tuya::tz_relay_din_led_indicator()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
