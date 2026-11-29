// Nous A11Z — 3-channel power strip with total energy monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/nous.ts).

device(#{
    fingerprint: [#{ model_id: "TS011F", manufacturer_name: "_TZ3210_6cmeijtd" }],
    model: "A11Z",
    vendor: "Nous",
    description: "3-channel power strip with total energy monitoring",
    endpoints: #{ l1: 1, l2: 2, l3: 3 },
    multi_endpoint: true,
    multi_endpoint_skip: ["energy", "current", "voltage", "power"],
    extend: [
        tuya::common_private_cluster(),
        tuya::base(),
        tuya::on_off(#{
            power_on_behavior2: true,
            on_off_countdown: true,
            indicator_mode: true,
            child_lock: true,
            switch_type_button: true,
            endpoints: ["l1", "l2", "l3"],
        }),
        electricity_meter(#{
            current: #{ divisor: 1000, multiplier: 1 },
            voltage: #{ divisor: 1, multiplier: 1 },
            power: #{ divisor: 1, multiplier: 1 },
            energy: #{ divisor: 100, multiplier: 1 },
            fz_electrical_measurement: tuya::ts011f_electrical_measurement(),
        }),
        identify(),
    ],
    configure: [
        // tuya.configureMagicPacket
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
