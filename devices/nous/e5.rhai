// Nous E5 — Temperature & humidity
// Port of the zigbee-herdsman-converters definition (src/devices/nous.ts).

device(#{
    fingerprint: [#{ model_id: "TS0201", manufacturer_name: "_TZ3000_lbtpiody" }],
    model: "E5",
    vendor: "Nous",
    description: "Temperature & humidity",
    from_zigbee: [fz::temperature(), fz::humidity()],
    exposes: [e::temperature(), e::humidity()],
    extend: [battery()],
});
