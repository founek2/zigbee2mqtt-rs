// Nordtronic 98426061 — Remote Control
// Port of the zigbee-herdsman-converters definition (src/devices/nordtronic.ts, "98426061").

device(#{
    fingerprint: [
        #{ model_id: "WSZ 98426061", manufacturer_name: "Nordtronic A/S" },
        #{ model_id: "WSZ 98426061", manufacturer_name: "Nordtronic" },
        #{ model_id: "98426061", manufacturer_name: "Nordtronic A/S" },
        #{ model_id: "98426061", manufacturer_name: "Nordtronic" },
    ],
    model: "98426061",
    vendor: "Nordtronic",
    description: "Remote Control",

    extend: [
        battery(),
        identify(),
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(),
    ],
});
