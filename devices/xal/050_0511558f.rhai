// XAL 050-0511558F — Cable suspended spotlight for Just MOVE IT 25 track
// Port of the zigbee-herdsman-converters definition (src/devices/xal.ts, "050-0511558F").

device(#{
    zigbee_model: ["050-0511558F"],
    model: "050-0511558F",
    vendor: "XAL",
    description: "Cable suspended spotlight for Just MOVE IT 25 track",

    extend: [
        light(),
    ],
});
