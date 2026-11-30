// OSRAM 595UGR22 — OSRAM LED panel TW 595 UGR22
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "595UGR22").

device(#{
    zigbee_model: ["Panel TW 595 UGR22"],
    model: "595UGR22",
    vendor: "OSRAM",
    description: "OSRAM LED panel TW 595 UGR22",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
