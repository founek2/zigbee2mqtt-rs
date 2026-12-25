// Sengled E1E-G7F — Smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E1E-G7F").

device(#{
    zigbee_model: ["E1E-G7F"],
    model: "E1E-G7F",
    vendor: "Sengled",
    description: "Smart switch",
    ota: true,

    extend: [
        extend(#{
            exposes: [e::action(["on", "up", "down", "off", "on_double", "on_long", "off_double", "off_long"])],
            from_zigbee: [
                // sengledSwitchAction: the sixth byte of the raw frame is the command, an eighth byte of 2
                // a long press (repeated about every second until release) of up or down
                #{ cluster: "64528", types: ["raw"],
                   convert: |msg, meta| {
                       let lookup = #{ "1": "on", "2": "up", "3": "down", "4": "off", "5": "on_double",
                                       "6": "on_long", "7": "off_double", "8": "off_long" };
                       let raw = msg.data.raw;
                       let action = if raw.len() > 5 { lookup[`${raw[5]}`] } else { () };
                       if raw.len() > 7 && raw[7] == 2 {
                           return #{ action: `${if action == () { "undefined" } else { action }}_long` };
                       }
                       #{ action: action }
                   } },
            ],
        }),
    ],
});
