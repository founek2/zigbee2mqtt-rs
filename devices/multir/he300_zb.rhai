// MultIR HE300_ZB — Human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/multir.ts, "HE300_ZB").

device(#{
    zigbee_model: ["HE300_ZB"],
    model: "HE300_ZB",
    vendor: "MultIR",
    description: "Human presence sensor",

    exposes: [
        e::occupancy(),
        e::enum_("human_motion_state", access::STATE, ["none", "active", "static"]).with_description("Human Motion State"),
    ],

    from_zigbee: [fz::occupancy(), #{ cluster: "msOccupancySensing", types: ["attributeReport", "readResponse"],
           // 0 none, 1 active, 2 static; other values by bits 0 (active) and 1 (static)
           convert: |msg, meta| {
               let v = msg.data.occupancy ?? 0;
               let state = if (v & 0x02) != 0 { "static" } else if (v & 0x01) != 0 { "active" } else { "none" };
               #{ occupancy: (v & 0x03) != 0, human_motion_state: state }
           } }],

    extend: [
        illuminance(),
        numeric(#{ name: "occupancy_distance", cluster: 1030, attribute: #{ id: 41477, type: 32 }, description: "Motion Range Detection (meter)", value_min: 2, value_max: 6, entity_category: "config" }),
        numeric(#{ name: "unmanned_duration", cluster: 1030, attribute: #{ id: 41478, type: 33 }, description: "Ultrasonic occupied to unoccupied delay (seconds)", value_min: 0, value_max: 65535, entity_category: "config" }),
        enum_lookup(#{ name: "sensitivity", cluster: 1030, attribute: #{ id: 41475, type: 48 }, description: "Sensitivity of human presence detection", lookup: [["low", 0], ["medium", 1], ["high", 2]], entity_category: "config" }),
    ],
});
