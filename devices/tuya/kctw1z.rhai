// Tuya KCTW1Z — Temperature & humidity sensor with LCD
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "KCTW1Z").

// fzLocal.humidity10: humidity in tenths of a percent, dropped outside 0..100
fn humidity10() {
    #{ cluster: "msRelativeHumidity", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let humidity = msg.data.measuredValue / 10.0;
           if humidity >= 0.0 && humidity <= 100.0 { #{ humidity: humidity } } else { () }
       } }
}

// fzLocal.temperature_unit
fn temperature_unit_from_zigbee() {
    #{ cluster: "manuSpecificTuya2", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let unit = msg.data["57355"];
           if unit == () { #{} } else { #{ temperature_unit: get_from_lookup(unit, #{ "0": "celsius", "1": "fahrenheit" }) } }
       } }
}

// tzLocal.temperature_unit: `{celsius: 0, fahrenheit: 1}[value]`, undefined is written as 0
fn temperature_unit_to_zigbee() {
    #{ key: ["temperature_unit"],
       convert_set: |key, value, meta| {
           assert_string(value, "temperature_unit");
           let unit = switch value { "fahrenheit" => 1, _ => 0 };
           [zcl::write("manuSpecificTuya2", 57355, "enum8", unit)]
       } }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_itnrsufe" },
    ],
    model: "KCTW1Z",
    vendor: "Tuya",
    description: "Temperature & humidity sensor with LCD",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
        e::battery_voltage(),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Current display unit"),
    ],

    from_zigbee: [fz::temperature(), humidity10(), temperature_unit_from_zigbee(), fz::battery()],
    to_zigbee: [temperature_unit_to_zigbee()],

    extend: [
        tuya::base(#{ force_time_updates: true }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage", "batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
