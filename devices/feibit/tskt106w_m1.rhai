// Feibit TSKT106W-M1 — Portable Smart Socket
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "TSKT106W-M1").

device(#{
    zigbee_model: ["FB56+SKT06HM1.1"],
    model: "TSKT106W-M1",
    vendor: "Feibit",
    description: "Portable Smart Socket",

    extend: [
        device_endpoints(#{ endpoints: [["holes", 16], ["usb", 17]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["holes", "usb"] }),
    ],
});
