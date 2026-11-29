// Tuya TS011F_4 — 2 gang plug
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_4").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_rqbjepe8" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_uwkja6z1" },
    ],
    model: "TS011F_4",
    vendor: "Tuya",
    description: "2 gang plug",
    white_label: [
        #{ vendor: "Nous", model: "A4Z", description: "2 gang outdoor plug", fingerprint: [#{ manufacturer_name: "_TZ3000_rqbjepe8" }, #{ manufacturer_name: "_TZ3000_uwkja6z1" }] },
    ],
    ota: true,
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["energy", "current", "voltage", "power"],

    extend: [
        tuya::base(),
        tuya::on_off(#{ electrical_measurements: true, power_outage_memory: true, indicator_mode: true, child_lock: true, endpoints: ["l1", "l2"] }),
        tuya::electricity_measurement_poll(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
