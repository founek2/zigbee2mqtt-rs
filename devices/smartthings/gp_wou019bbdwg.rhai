// SmartThings GP-WOU019BBDWG — Outlet with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "GP-WOU019BBDWG").

device(#{
    zigbee_model: ["ZB-ONOFFPlug-D0005"],
    model: "GP-WOU019BBDWG",
    vendor: "SmartThings",
    description: "Outlet with power meter",

    extend: [
        on_off(),
        electricity_meter(#{ current: false, voltage: false }),
    ],
});
