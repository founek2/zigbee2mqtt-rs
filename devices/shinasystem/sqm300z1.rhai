// ShinaSystem SQM300Z1 — SiHAS big button switch 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SQM300Z1").

device(#{
    zigbee_model: ["SQM300Z1"],
    model: "SQM300Z1",
    vendor: "ShinaSystem",
    description: "SiHAS big button switch 1 gang",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
