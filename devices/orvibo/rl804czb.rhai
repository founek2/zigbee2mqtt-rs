// ORVIBO RL804CZB — Zigbee LED controller RGB + CCT or RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "RL804CZB").

device(#{
    zigbee_model: ["8643db61de35494d93e72c1289b526a3"],
    model: "RL804CZB",
    vendor: "ORVIBO",
    description: "Zigbee LED controller RGB + CCT or RGBW",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
