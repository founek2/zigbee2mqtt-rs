// KMPCIL KMPCIL_RES005 — Environment sensor
// Port of the zigbee-herdsman-converters definition (src/devices/kmpcil.ts, "KMPCIL_RES005").
// The occupancy is a binary input, the switch a binary output (`tzLocal.kmpcil_res005_on_off`).

device(#{
    zigbee_model: ["RES005"],
    model: "KMPCIL_RES005",
    vendor: "KMPCIL",
    description: "Environment sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::pressure(),
        e::occupancy(),
        e::switch_(),
    ],

    from_zigbee: [
        fz::battery(),
        fz::temperature(),
        fz::humidity(),
        fz::pressure(),
        #{ cluster: "genBinaryInput", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| #{ occupancy: msg.data.presentValue == 1 } },
        #{ cluster: "genBinaryOutput", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| #{ state: if msg.data.presentValue == 0 { "OFF" } else { "ON" } } },
    ],
    to_zigbee: [
        #{ key: ["state"],
           convert_set: |key, value, meta| {
               assert_string(value, key);
               let value = value.to_lower();
               validate_value(value, ["toggle", "off", "on"]);
               let write = |on| zcl::write("genBinaryOutput", [["presentValue", if on { 1 } else { 0 }]], #{ disable_default_response: true });
               if value == "toggle" {
                   let state = meta.state.state;
                   if state == () { throw "Cannot toggle, state not known yet"; }
                   return #{ actions: [write.call(state == "OFF")], state: #{ state: if state == "OFF" { "ON" } else { "OFF" } } };
               }
               let state = value.to_upper();
               #{ actions: [write.call(state != "OFF")], state: #{ state: state } }
           },
           convert_get: |key, meta| [zcl::read("genBinaryOutput", ["presentValue"])] },
    ],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 8 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 8 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 8 }),
        zcl::bind("msPressureMeasurement", #{ endpoint: 8 }),
        zcl::bind("genBinaryInput", #{ endpoint: 8 }),
        zcl::bind("genBinaryOutput", #{ endpoint: 8 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 8 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 8 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 1, 120, 1, #{ endpoint: 8 }),
        // measuredValue as uint16 instead of int16 (https://github.com/Koenkk/zigbee-herdsman/pull/191)
        zcl::report("msPressureMeasurement", #{ id: 0, type: "uint16" }, 2, 3600, 3, #{ endpoint: 8 }),
        zcl::write("genBinaryInput", 81, "bool", 1, #{ endpoint: 8, disable_default_response: true }),
        zcl::write("genBinaryInput", 257, "uint32", 25, #{ endpoint: 8, disable_default_response: true }),
        zcl::report("genBinaryInput", "presentValue", 0, 30, 1, #{ endpoint: 8 }),
        zcl::write("genBinaryOutput", 81, "bool", 1, #{ endpoint: 8, disable_default_response: true }),
        zcl::report("genBinaryOutput", "presentValue", 0, 30, 1, #{ endpoint: 8 }),
    ],
});
