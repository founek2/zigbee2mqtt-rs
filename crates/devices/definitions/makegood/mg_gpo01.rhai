// MakeGood MG-GPO01 — Double Zigbee power point
// Port of the zigbee-herdsman-converters definition (src/devices/makegood.ts, "MG-GPO01").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_bep7ccew" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_qlmnxmac" },
    ],
    model: "MG-GPO01",
    vendor: "MakeGood",
    description: "Double Zigbee power point",
    white_label: [
        #{ vendor: "Melery", model: "_TZ3210_qlmnxmac", description: "2 gang power point with power monitoring", fingerprint: [#{ manufacturer_name: "_TZ3210_qlmnxmac" }] },
    ],
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "current", "voltage", "energy"],

    from_zigbee: [fz::identify(), fz::on_off(), fz::electrical_measurement(), fz::metering(), fz::power_on_behavior()],
    to_zigbee: [tz::on_off(), tz::power_on_behavior(), tz::electrical_measurement_power()],

    extend: [
        device_endpoints(#{ endpoints: [["right", 1], ["left", 2]] }),
        identify(),
        tuya::base(),
        tuya::on_off(#{ endpoints: ["right", "left"], power_outage_memory: true, indicator_mode: true, child_lock: true, on_off_countdown: true, electrical_measurements: true }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1, min: 5, max: 3600, change: 1 }),
        reporting::rms_current(#{ endpoint: 1, min: 5, max: 3600, change: 1 }),
        reporting::active_power(#{ endpoint: 1, min: 5, max: 3600, change: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1, min: 5, max: 3600, change: 5 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1, acPowerDivisor: 1, acPowerMultiplier: 1, acVoltageDivisor: 1, acVoltageMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
