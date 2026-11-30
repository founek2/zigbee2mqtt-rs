// Immax 07752L — NEO smart internal double socket
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07752L").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_jak16dll" },
    ],
    model: "07752L",
    vendor: "Immax",
    description: "NEO smart internal double socket",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "current", "voltage", "energy"],

    extend: [
        tuya::base(),
        tuya::on_off(#{ electrical_measurements: true, power_outage_memory: true, indicator_mode: true, child_lock: true, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 10, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
