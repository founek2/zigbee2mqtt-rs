// SmartThings GP-LBU019BBAWU — Smart bulb
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "GP-LBU019BBAWU").

device(#{
    zigbee_model: ["zbt-dimlight-gls0006"],
    model: "GP-LBU019BBAWU",
    vendor: "SmartThings",
    description: "Smart bulb",

    extend: [
        light(),
    ],
});
