// Custom devices (DiY) ZigUP — CC2530 based Zigbee relais, switch, sensor and router
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "ZigUP").

import "local";

device(#{
    zigbee_model: ["ZigUP"],
    model: "ZigUP",
    vendor: "Custom devices (DiY)",
    description: "CC2530 based Zigbee relais, switch, sensor and router",

    exposes: [
        e::switch_(),
    ],

    from_zigbee: [local::fz_zigup()],
    to_zigbee: [tz::on_off(), tz::light_color(), local::tz_zigup_lock()],
});
