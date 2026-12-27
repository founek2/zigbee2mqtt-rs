// Immax 07504L — Neo outdoor smart siren (IP65)
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07504L").

device(#{
    zigbee_model: ["TS0219"],
    model: "07504L",
    vendor: "Immax",
    description: "Neo outdoor smart siren (IP65)",
    disable_default_response: true,
    device_type: "EndDevice",

    exposes: [
        e::battery(),
        e::battery_low(),
        e::battery_voltage(),
        e::binary("alarm", access::ALL, true, false),
        e::numeric("volume", access::ALL).with_description("Volume of siren").with_value_min(0).with_value_max(50).with_preset("off", 0, "off").with_preset("low", 5, "low volume").with_preset("medium", 25, "medium volume").with_preset("high", 50, "high volume"),
        e::numeric("duration", access::ALL).with_unit("s").with_description("Duration of alarm").with_value_min(0).with_value_max(3600),
        e::numeric("light", access::ALL).with_description("Strobe light level").with_value_min(0).with_value_max(100).with_preset("off", 0, "off light").with_preset("low", 30, "low light").with_preset("medium", 60, "medium light").with_preset("high", 100, "high light"),
        e::enum_("power_source", access::STATE, ["mains", "battery"]).with_description("The current power source"),
    ],

    from_zigbee: [
        #{ cluster: "ssIasWd", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let d = msg.data;
               let result = #{};
               if d.maxDuration != () { result.duration = d.maxDuration; }
               if d["0"] != () { result.duration = d["0"]; }
               // the strobe light and the volume, attributes herdsman does not name
               if d["1"] != () { result.light = d["1"]; }
               if d["2"] != () { result.volume = map_number_range(d["2"], 100, 0, 0, 100); }
               result
           } },
        fz::battery(),
        #{ cluster: "genBasic", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let result = #{};
               if msg.data.powerSource != () { result.power_source = if msg.data.powerSource == 2 { "mains" } else { "battery" }; }
               result
           } },
        #{ cluster: "ssIasZone", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let result = #{};
               if msg.data.zoneStatus != () { result.alarm = msg.data.zoneStatus == 17; }
               result
           } },
    ],
    to_zigbee: [
        // only startwarninginfo counts: the device uses its stored duration, strobe and volume
        #{ key: ["alarm"],
           convert_set: |key, value, meta| {
               let info = if js_truthy(value) { 16 } else { 0 };
               [zcl::command("ssIasWd", "startWarning", #{ startwarninginfo: info, warningduration: 0, strobedutycycle: 0, strobelevel: 0 })]
           },
           convert_get: |key, meta| [zcl::read("ssIasZone", ["zoneStatus"])] },
        #{ key: ["duration"],
           convert_set: |key, value, meta| [zcl::write("ssIasWd", [["maxDuration", value]])],
           convert_get: |key, meta| [zcl::read("ssIasWd", ["maxDuration"])] },
        #{ key: ["volume"],
           convert_set: |key, value, meta| {
               assert_number(value);
               [zcl::write("ssIasWd", 2, "uint8", map_number_range(value, 0, 100, 100, 0))]
           },
           convert_get: |key, meta| [zcl::read("ssIasWd", [0x0002])] },
        #{ key: ["light"],
           convert_set: |key, value, meta| [zcl::write("ssIasWd", 1, "uint8", value)],
           convert_get: |key, meta| [zcl::read("ssIasWd", [0x0001])] },
        tz::power_source(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("ssIasWd", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("ssIasZone", "zoneStatus", 0, 65000, 1, #{ endpoint: 1 }),
        zcl::read("genBasic", ["powerSource"], #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["zoneState", "iasCieAddr", "zoneId", "zoneStatus"], #{ endpoint: 1 }),
        zcl::read("ssIasWd", ["maxDuration", 0x0002, 0x0001], #{ endpoint: 1 }),
    ],
});
