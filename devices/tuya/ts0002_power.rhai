// Tuya TS0002_power — 2 gang switch with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0002_power").

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_aaifmpuq" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_irrmjcgi" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_huvxrx4i" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_pxfjrzyj" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_hopb2kjm" },
    ],
    model: "TS0002_power",
    vendor: "Tuya",
    description: "2 gang switch with power monitoring",
    white_label: [
        #{ vendor: "Tuya", model: "XSH01B", description: "2 gang switch module with power monitoring", fingerprint: [#{ manufacturer_name: "_TZ3000_irrmjcgi" }] },
        #{ vendor: "Nous", model: "B3Z", description: "2 gang switch module with power monitoring", fingerprint: [#{ manufacturer_name: "_TZ3000_aaifmpuq" }, #{ manufacturer_name: "_TZ3000_hopb2kjm" }] },
    ],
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
