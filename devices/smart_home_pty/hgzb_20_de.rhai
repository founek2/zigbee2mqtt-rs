// Smart Home Pty HGZB-20-DE — Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/smart_home_pty.ts, "HGZB-20-DE").

device(#{
    zigbee_model: ["FNB56-SKT1EHG1.2"],
    model: "HGZB-20-DE",
    vendor: "Smart Home Pty",
    description: "Power plug",

    extend: [
        on_off(),
    ],
});
