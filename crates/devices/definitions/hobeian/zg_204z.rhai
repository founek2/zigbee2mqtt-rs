// HOBEIAN ZG-204Z — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-204Z").

device(#{
    zigbee_model: ["ZG-204Z"],
    model: "ZG-204Z",
    vendor: "HOBEIAN",
    description: "Motion sensor",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::enum_("sensitivity", access::ALL, ["low", "medium", "high"]).with_description("PIR sensor sensitivity"),
        e::enum_("keep_time", access::ALL, [30, 60, 120]).with_description("PIR keep time in seconds"),
    ],

    from_zigbee: [fz_zg204_attr(), fz::battery()],
    to_zigbee: [
        tz_zg204_attr(),
    ],

    extend: [
        quirk_checkin_interval(15000),
        // no keepAliveTimeout for ZG-204Z: https://github.com/Koenkk/zigbee2mqtt/issues/30676
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1"] }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});

// fzLocal.zg204_attr
fn fz_zg204_attr() {
    #{ cluster: "ssIasZone", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let d = msg.data;
           let result = #{};
           if d.zoneStatus != () {
               let occupancy = fz::ias_occupancy_alarm_1_report().convert(msg, meta);
               if occupancy != () { result += occupancy; }
           }
           // lookup[value]: undefined (left out) for other values
           if d.currentZoneSensitivityLevel != () {
               let sensitivity = switch d.currentZoneSensitivityLevel { 0 => "low", 1 => "medium", 2 => "high" };
               if sensitivity != () { result.sensitivity = sensitivity; }
           }
           if d["61441"] != () {
               let keep_time = switch d["61441"] { 0 => 30, 1 => 60, 2 => 120 };
               if keep_time != () { result.keep_time = keep_time; }
           }
           result
       } }
}

// tzLocal.zg204_attr: no state, the device reports it. The get also reads `zoneStatus`, as reading
// may interfere with occupancy changes
fn tz_zg204_attr() {
    #{ key: ["sensitivity", "keep_time"],
       convert_set: |key, value, meta| {
           if key == "sensitivity" {
               let level = get_from_lookup(value, [["low", 0], ["medium", 1], ["high", 2]]);
               [zcl::write("ssIasZone", "currentZoneSensitivityLevel", "uint8", level)]
           } else {
               let keep_time = get_from_lookup(value, #{ "30": 0, "60": 1, "120": 2 });
               [zcl::write("ssIasZone", 61441, "uint8", keep_time)]
           }
       },
       convert_get: |key, meta| [zcl::read("ssIasZone", ["currentZoneSensitivityLevel", 61441, "zoneStatus"])] }
}
