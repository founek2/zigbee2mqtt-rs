// XAL 050-0131558M — Spotlight for Just MOVE IT 25 track
// Port of the zigbee-herdsman-converters definition (src/devices/xal.ts, "050-0131558M").

device(#{
    zigbee_model: ["050-0131558M"],
    model: "050-0131558M",
    vendor: "XAL",
    description: "Spotlight for Just MOVE IT 25 track",

    extend: [
        light(),
    ],
});
