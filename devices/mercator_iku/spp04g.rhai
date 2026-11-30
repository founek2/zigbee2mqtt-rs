// Mercator Ikuü SPP04G — Quad power point
// Port of the zigbee-herdsman-converters definition (src/devices/mercator.ts, "SPP04G").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_yvxjawlt" },
    ],
    model: "SPP04G",
    vendor: "Mercator Ikuü",
    description: "Quad power point",
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["current", "voltage", "power", "energy"],

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true, electrical_measurements: true, endpoints: ["left", "right"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
