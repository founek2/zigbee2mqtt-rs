// BlitzWolf BW-SS7_1gang — Zigbee 3.0 smart light switch module 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/blitzwolf.ts, "BW-SS7_1gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TYZB01_aneiicmq" },
    ],
    model: "BW-SS7_1gang",
    vendor: "BlitzWolf",
    description: "Zigbee 3.0 smart light switch module 1 gang",
    to_zigbee: [tz::TYZB01_on_off()],

    extend: [
        on_off(),
    ],
});
