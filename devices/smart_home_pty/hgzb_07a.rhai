// Smart Home Pty HGZB-07A — RGBW Downlight
// Port of the zigbee-herdsman-converters definition (src/devices/smart_home_pty.ts, "HGZB-07A").

device(#{
    zigbee_model: ["FB56-ZCW11HG1.2", "FB56-ZCW11HG1.4"],
    model: "HGZB-07A",
    vendor: "Smart Home Pty",
    description: "RGBW Downlight",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
