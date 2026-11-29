// Nous B3Z — 2 gang switch module with power monitoring
// Port of the zigbee-herdsman-converters definition "TS0002_power" (src/devices/tuya.ts); B3Z is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "B3Z", ..., ["_TZ3000_aaifmpuq", ...])`.

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_aaifmpuq" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_hopb2kjm" },
    ],
    model: "B3Z",
    vendor: "Nous",
    description: "2 gang switch module with power monitoring",
    ota: true,
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["energy", "current", "voltage", "power"],
    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, endpoints: ["l1", "l2"], electrical_measurements: true, on_off_countdown: true }),
    ],
    configure: [
        zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe], #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 10, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
