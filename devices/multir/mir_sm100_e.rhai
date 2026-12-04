// MultIR MIR-SM100-E — Smoke sensor
// Port of the zigbee-herdsman-converters definition (src/devices/multir.ts, "MIR-SM100-E").

device(#{
    zigbee_model: ["MIR-SM100-E"],
    model: "MIR-SM100-E",
    vendor: "MultIR",
    description: "Smoke sensor",

    exposes: [
        e::enum_("silence", access::SET, ["ON"]).with_description("After enabling mute, it will return to detection state after 90 seconds."),
    ],

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
    ],
});
