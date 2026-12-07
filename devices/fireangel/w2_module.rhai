// FireAngel W2-Module — Carbon monoxide sensor
// Port of the zigbee-herdsman-converters definition (src/devices/fireangel.ts, "W2-Module").

device(#{
    zigbee_model: ["Alarm_SD_Device"],
    model: "W2-Module",
    vendor: "FireAngel",
    description: "Carbon monoxide sensor",

    exposes: [
        e::carbon_monoxide(),
        e::battery(),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"], convert: |msg, meta| #{ carbon_monoxide: (msg.data.zonestatus & (1 << 8)) > 8 } }, fz::battery()],
});
