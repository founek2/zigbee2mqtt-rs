// zunzunbee SSWZ8T — Slate switch (8-button touch controller)
// Port of the zigbee-herdsman-converters definition (src/devices/zunzunbee.ts, "SSWZ8T").

device(#{
    fingerprint: [
        #{ manufacturer_name: "zunzunbee", model_id: "SSWZ8T" },
    ],
    model: "SSWZ8T",
    vendor: "zunzunbee",
    description: "Slate switch (8-button touch controller)",

    exposes: [
        e::action(["button_1_short_press", "button_1_long_press", "button_2_short_press", "button_2_long_press", "button_3_short_press", "button_3_long_press", "button_4_short_press", "button_4_long_press", "button_5_short_press", "button_5_long_press", "button_6_short_press", "button_6_long_press", "button_7_short_press", "button_7_long_press", "button_8_short_press", "button_8_long_press"]),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["attributeReport", "readResponse", "commandStatusChangeNotification"],
           // bit 0 the press type, bits 1..8 the button (one bit each)
           convert: |msg, meta| {
               let z = if "zoneStatus" in msg.data { msg.data.zoneStatus } else if "zonestatus" in msg.data { msg.data.zonestatus } else { return (); };
               let press = if (z & 0x0001) != 0 { "long_press" } else { "short_press" };
               let button = switch z & 0x01fe { 2 => 1, 4 => 2, 8 => 3, 16 => 4, 32 => 5, 64 => 6, 128 => 7, 256 => 8 };
               if button == () { () } else { #{ action: `button_${button}_${press}` } }
           } }],

    extend: [
        battery(),
        temperature(),
    ],
});
