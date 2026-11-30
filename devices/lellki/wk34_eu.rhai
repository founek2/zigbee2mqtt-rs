// LELLKI WK34-EU — Power socket EU (with power monitoring)
// Port of the zigbee-herdsman-converters definition (src/devices/lellki.ts, "WK34-EU").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_0yxeawjt" },
    ],
    model: "WK34-EU",
    vendor: "LELLKI",
    description: "Power socket EU (with power monitoring)",

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true, electrical_measurements: true }),
        tuya::electricity_measurement_poll(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
