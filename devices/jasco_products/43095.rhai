// Jasco Products 43095 — Zigbee smart plug-in switch with energy metering
// Port of the zigbee-herdsman-converters definition (src/devices/jasco.ts, "43095").

device(#{
    zigbee_model: ["43095"],
    model: "43095",
    vendor: "Jasco Products",
    description: "Zigbee smart plug-in switch with energy metering",

    from_zigbee: [fz::command_on_state(), fz::command_off_state()],

    extend: [
        on_off(),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
