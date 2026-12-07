// Tuya LCZ030 — Temperature & humidity & illuminance sensor with display
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "LCZ030").

// fzLocal.ts0201_temperature_humidity_alarm
fn alarm_from_zigbee() {
    #{ cluster: "manuSpecificTuya2", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let d = msg.data;
           let result = #{};
           if d.alarmTemperatureMax != () { result.alarm_temperature_max = d.alarmTemperatureMax; }
           if d.alarmTemperatureMin != () { result.alarm_temperature_min = d.alarmTemperatureMin; }
           if d.alarmHumidityMax != () { result.alarm_humidity_max = d.alarmHumidityMax; }
           if d.alarmHumidityMin != () { result.alarm_humidity_min = d.alarmHumidityMin; }
           // lookup[value]: undefined (left out) for other values
           if d.alarmHumidity != () {
               let alarm = switch d.alarmHumidity { 0 => "below_min_humdity", 1 => "over_humidity", 2 => "off" };
               if alarm != () { result.alarm_humidity = alarm; }
           }
           if d.alarmTemperature != () {
               let alarm = switch d.alarmTemperature { 0 => "below_min_temperature", 1 => "over_temperature", 2 => "off" };
               if alarm != () { result.alarm_temperature = alarm; }
           }
           result
       } }
}

// tzLocal.ts0201_temperature_humidity_alarm: written by id as int16 (herdsman's cluster
// definition has uint16)
fn alarm_to_zigbee() {
    #{ key: ["alarm_humidity_max", "alarm_humidity_min", "alarm_temperature_max", "alarm_temperature_min"],
       convert_set: |key, value, meta| {
           let attribute = switch key {
               "alarm_temperature_max" => 0xd00a,
               "alarm_temperature_min" => 0xd00b,
               "alarm_humidity_max" => 0xd00d,
               "alarm_humidity_min" => 0xd00e,
           };
           [zcl::write("manuSpecificTuya2", attribute, "int16", value)]
       } }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_qaaysllp" },
    ],
    model: "LCZ030",
    vendor: "Tuya",
    description: "Temperature & humidity & illuminance sensor with display",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
        e::numeric("alarm_temperature_max", access::STATE_SET).with_unit("°C").with_description("Alarm temperature max").with_value_min(-20).with_value_max(80),
        e::numeric("alarm_temperature_min", access::STATE_SET).with_unit("°C").with_description("Alarm temperature min").with_value_min(-20).with_value_max(80),
        e::numeric("alarm_humidity_max", access::STATE_SET).with_unit("%").with_description("Alarm humidity max").with_value_min(0).with_value_max(100),
        e::numeric("alarm_humidity_min", access::STATE_SET).with_unit("%").with_description("Alarm humidity min").with_value_min(0).with_value_max(100),
        e::enum_("alarm_humidity", access::STATE, ["below_min_humdity", "over_humidity", "off"]).with_description("Alarm humidity status"),
        e::enum_("alarm_temperature", access::STATE, ["below_min_temperature", "over_temperature", "off"]).with_description("Alarm temperature status"),
    ],

    from_zigbee: [fz::battery(), fz::temperature(), fz::humidity(), alarm_from_zigbee()],
    to_zigbee: [alarm_to_zigbee()],

    extend: [
        tuya::base(),
        illuminance(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("manuSpecificTuya2", #{ endpoint: 1 }),
    ],
});
