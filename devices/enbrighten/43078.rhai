// Enbrighten 43078 — Zigbee in-wall smart switch with energy monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/enbrighten.ts, "43078").

device(#{
    zigbee_model: ["43078"],
    model: "43078",
    vendor: "Enbrighten",
    description: "Zigbee in-wall smart switch with energy monitoring",

    extend: [
        identify(),
        on_off(#{ configure_reporting: true, power_on_behavior: false }),
        electricity_meter(#{ cluster: "metering" }),
        commands_on_off(#{ commands: ["on", "off"], bind: true }),
    ],
});
