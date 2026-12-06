// Feibit STH01ZB — Smart temperature & humidity Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "STH01ZB").

device(#{
    zigbee_model: ["FNB56-THM14FB2.4", "FNB54-THM17ML1.1", "FB56-THM12HM1.2", "FNB56-THM14FB2.5"],
    model: "STH01ZB",
    vendor: "Feibit",
    description: "Smart temperature & humidity Sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],
});
