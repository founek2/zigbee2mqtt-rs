// MultIR MIR-SM200 — Smoke sensor
// Port of the zigbee-herdsman-converters definition (src/devices/multir.ts, "MIR-SM200").

device(#{
    zigbee_model: ["MIR-SM200"],
    model: "MIR-SM200",
    vendor: "MultIR",
    description: "Smoke sensor",

    exposes: [
        e::enum_("silence", access::SET, ["ON"]).with_description("After enabling mute, it will return to detection state after 90 seconds."),
    ],
    to_zigbee: [#{ key: ["silence"],
           convert_set: |key, value, meta| if value == "ON" { [zcl::command("genOnOff", "off", #{})] } else { [] } }],

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
