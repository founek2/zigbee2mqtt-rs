// LELLKI XF-EU-S100-1-M — Touch switch 1 gang (with power monitoring)
// Port of the zigbee-herdsman-converters definition (src/devices/lellki.ts, "XF-EU-S100-1-M").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_z6fgd73r" },
    ],
    model: "XF-EU-S100-1-M",
    vendor: "LELLKI",
    description: "Touch switch 1 gang (with power monitoring)",

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true, electrical_measurements: true }),
        tuya::electricity_measurement_poll(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
