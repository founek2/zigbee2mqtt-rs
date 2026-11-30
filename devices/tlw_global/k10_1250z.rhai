// TLW Global K10-1250Z — 12V LED smart driver 50W with 6-port micro plug connector
// Port of the zigbee-herdsman-converters definition (src/devices/tlwglobal.ts, "K10-1250Z").

device(#{
    zigbee_model: ["K10-1250Z"],
    model: "K10-1250Z",
    vendor: "TLW Global",
    description: "12V LED smart driver 50W with 6-port micro plug connector",

    extend: [
        light(),
    ],
});
