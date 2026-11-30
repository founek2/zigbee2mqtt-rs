// Custom devices (DiY) TLSR-DIY-ZR01-LIGHT-CCT — CCT LED lamp/dimmer with custom firmware
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "TLSR-DIY-ZR01-LIGHT-CCT").

device(#{
    zigbee_model: ["LIGHT-CCT-TRK", "LIGHT-CCT-STR", "LIGHT-CCT-CUST"],
    model: "TLSR-DIY-ZR01-LIGHT-CCT",
    vendor: "Custom devices (DiY)",
    description: "CCT LED lamp/dimmer with custom firmware",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [130, 560], startup: false }, configure_reporting: true }),
        identify(),
    ],
});
