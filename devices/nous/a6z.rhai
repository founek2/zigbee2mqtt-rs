// Nous A6Z — Outdoor smart socket
// Port of the zigbee-herdsman-converters definition "TS011F_plug_1" (src/devices/tuya.ts); A6Z is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "A6Z", ..., ["_TZ3000_266azbg3", ...])`.
// A _TZ3000_266azbg3 plug reporting an application version of TS011F_plug_3 is A6Z_polling.

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_266azbg3" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3008_avdpejns" },
    ],
    model: "A6Z",
    vendor: "Nous",
    description: "Outdoor smart socket",
    ota: true,
    extend: [
        tuya::base(),
        tuya::on_off(#{
            electrical_measurements: "ts011f",
            power_outage_memory: #{ unless_manufacturer: ["_TZ3000_cicwjqth"] },
            indicator_mode: #{ unless_manufacturer: ["_TZ3000_ww6drja5"] },
            child_lock: #{ unless_manufacturer: ["_TZ3000_cicwjqth"] },
            on_off_countdown: #{ unless_manufacturer: ["_TZ3000_cicwjqth"] },
            switch_type_button: #{ unless_manufacturer: ["_TZ3000_w0qqde0g", "_TZ3000_typdpbpg"] },
        }),
        identify(),
    ],
    configure: [
        // tuya.configureMagicPacket
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 10, #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        // the multipliers / divisors the device has override the defaults (not all have them)
        zcl::optional(zcl::read("haElectricalMeasurement", ["acVoltageMultiplier"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("haElectricalMeasurement", ["acVoltageDivisor"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("haElectricalMeasurement", ["acPowerMultiplier"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("haElectricalMeasurement", ["acPowerDivisor"], #{ endpoint: 1 })),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::attach_output_cluster("genOta", #{ endpoint: 1 }),
    ],
});
