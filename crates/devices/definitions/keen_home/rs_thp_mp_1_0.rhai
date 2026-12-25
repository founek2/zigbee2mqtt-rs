// Keen Home RS-THP-MP-1.0 — Temperature Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/keen_home.ts, "RS-THP-MP-1.0").

device(#{
    zigbee_model: ["RS-THP-MP-1.0"],
    model: "RS-THP-MP-1.0",
    vendor: "Keen Home",
    description: "Temperature Sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::pressure(),
        e::battery_voltage(),
    ],

    from_zigbee: [
        fz::battery(#{ voltage_to_percentage: "3V_2100" }),
        lumi::fz_temperature(),
        fz::humidity(),
        #{ cluster: "msPressureMeasurement", types: ["attributeReport", "readResponse"], convert: |msg, meta| #{ pressure: if msg.data.measuredValue != () { msg.data.measuredValue } else { js_parse_float(msg.data["32"]) / 1000.0 } } },
    ],

    extend: [
        force_power_source("Battery"),
    ],
});
