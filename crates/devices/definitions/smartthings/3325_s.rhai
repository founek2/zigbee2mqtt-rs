// SmartThings 3325-S — Motion sensor (2015 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "3325-S").

device(#{
    zigbee_model: ["3325-S"],
    fingerprint: [
        // The IDs below are from ZHA (zhaquirks/centralite/cl_3305S.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "3325", manufacturer_name: "CentraLite" },
    ],
    model: "3325-S",
    vendor: "SmartThings",
    description: "Motion sensor (2015 model)",

    exposes: [
        e::temperature(),
        e::occupancy(),
        e::battery(),
        e::tamper(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_occupancy_alarm_2(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
