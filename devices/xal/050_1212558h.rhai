// XAL 050-1212558H — Opal floodlight for Just MOVE IT 25 track
// Port of the zigbee-herdsman-converters definition (src/devices/xal.ts, "050-1212558H").

device(#{
    zigbee_model: ["050-1212558H"],
    model: "050-1212558H",
    vendor: "XAL",
    description: "Opal floodlight for Just MOVE IT 25 track",

    extend: [
        light(),
    ],
});
