// Develco AQSZB-110 — Air quality sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "AQSZB-110").

device(#{
    zigbee_model: ["AQSZB-110"],
    model: "AQSZB-110",
    vendor: "Develco",
    description: "Air quality sensor",
    ota: true,
    endpoints: #{ "default": 38 },

    extend: [
        develco::gen_basic_cluster(),
        develco::air_quality_cluster(),
        develco::read_gen_basic_primary_versions(),
        numeric(#{ name: "voc", cluster: "manuSpecificDevelcoAirQuality", attribute: "measuredValue", reporting: #{ min: "1_MINUTE", max: "1_HOUR", change: 10 }, description: "Measured VOC value", scale: |v, meta| v * 4.5, unit: "µg/m³", access: "STATE_GET", value_min: 0, value_max: 270000 }),
        develco::air_quality(),
        temperature(),
        humidity(),
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
        develco::battery_low_aa(),
    ],
});
