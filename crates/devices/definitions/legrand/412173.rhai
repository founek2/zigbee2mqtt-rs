// Legrand 412173 — DIN dry contactor module
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "412173").

device(#{
    zigbee_model: [" Dry contact\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "412173",
    vendor: "Legrand",
    description: "DIN dry contactor module",
    white_label: [
        #{ vendor: "BTicino", model: "FC80AC" },
    ],
    ota: true,

    exposes: [
        e::power().with_access(access::STATE_GET),
        e::enum_("device_mode", access::ALL, ["switch", "auto"]).with_description("switch: allow on/off, auto will use wired action via C1/C2 on contactor for example with HC/HP"),
    ],

    from_zigbee: [fz::identify(), fz::electrical_measurement(), legrand::fz_cluster_fc01()],
    to_zigbee: [legrand::tz_legrand_device_mode(), legrand::tz_identify(), tz::electrical_measurement_power()],

    extend: [
        legrand::devices_cluster(),
        on_off(),
    ],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", [0xf000], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["activePower", "powerAlarmEnabled", "powerAlarmWhThreshold", ], #{ endpoint: 1 }),
    ],
});
