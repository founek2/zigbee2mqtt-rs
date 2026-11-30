// easyiot ZB-WC01 — Curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-WC01").

device(#{
    zigbee_model: ["ZB-WC01"],
    model: "ZB-WC01",
    vendor: "easyiot",
    description: "Curtain motor",

    extend: [
        window_covering(#{ controls: ["lift"], configure_reporting: false }),
    ],
});
