// Centralite 3310-G — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "3310-G").

import "local";

device(#{
    zigbee_model: ["3310-G"],
    fingerprint: [
        // The IDs below are from ZHA (zhaquirks/centralite/cl_3310S.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "3310", manufacturer_name: "CentraLite" },
    ],
    model: "3310-G",
    vendor: "Centralite",
    description: "Temperature and humidity sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
    ],

    from_zigbee: [
        fz::temperature(),
        local::fz_d3310_humidity(),
        fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }),
    ],

    extend: [
        custom_cluster("manuSpecificCentraliteHumidity", 64581, #{ "measuredValue": #{ id: 0, type: 33, write: true, max: 65535 } }, #{ manufacturer_code: 4174 }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("manuSpecificCentraliteHumidity", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        zcl::report("manuSpecificCentraliteHumidity", "measuredValue", 10, 3600, 10, #{ manufacturer_code: 0x104e, endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
