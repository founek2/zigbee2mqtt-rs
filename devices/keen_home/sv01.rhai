// Keen Home SV01 — Smart vent
// Port of the zigbee-herdsman-converters definition (src/devices/keen_home.ts, "SV01").

device(#{
    zigbee_model: ["SV01-410-MP-1.0", "SV01-410-MP-1.1", "SV01-410-MP-1.4", "SV01-410-MP-1.5", "SV01-412-MP-1.0", "SV01-412-MP-1.1", "SV01-412-MP-1.3", "SV01-412-MP-1.4", "SV01-610-MP-1.0", "SV01-610-MP-1.1", "SV01-612-MP-1.0", "SV01-612-MP-1.1", "SV01-612-MP-1.2", "SV01-610-MP-1.4", "SV01-612-MP-1.4", "SV01-612-EP-1.4"],
    model: "SV01",
    vendor: "Keen Home",
    description: "Smart vent",

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
        e::temperature(),
        e::battery(),
        e::pressure(),
    ],

    from_zigbee: [fz::cover_position_via_brightness(), fz::temperature(), fz::battery(#{ dont_divide_percentage: true }), #{ cluster: "msPressureMeasurement", types: ["attributeReport", "readResponse"], convert: |msg, meta| #{ pressure: if msg.data.measuredValue != () { msg.data.measuredValue } else { js_parse_float(msg.data["32"]) / 1000.0 } } }],
    to_zigbee: [tz::cover_via_brightness()],

    configure: [
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msPressureMeasurement", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("msPressureMeasurement", "measuredValue", 10, 3600, 5, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
