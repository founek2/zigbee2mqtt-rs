// XingHuoYuan X2SK11 — Smart socket
// Port of the zigbee-herdsman-converters definition (src/devices/xinghuoyuan.ts, "X2SK11").

device(#{
    zigbee_model: ["X2SK11"],
    model: "X2SK11",
    vendor: "XingHuoYuan",
    description: "Smart socket",

    extend: [
        on_off(),
    ],
});
