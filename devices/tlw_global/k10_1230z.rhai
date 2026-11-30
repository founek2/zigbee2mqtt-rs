// TLW Global K10-1230Z — 12V LED smart driver 30W with 6-port micro plug connector
// Port of the zigbee-herdsman-converters definition (src/devices/tlwglobal.ts, "K10-1230Z").

device(#{
    zigbee_model: ["K10-1230Z"],
    model: "K10-1230Z",
    vendor: "TLW Global",
    description: "12V LED smart driver 30W with 6-port micro plug connector",

    extend: [
        light(),
    ],
});
