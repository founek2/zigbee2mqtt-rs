// Moes ZK-EU-2U — Zigbee 3.0 dual USB wireless socket plug
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZK-EU-2U").

device(#{
    zigbee_model: ["TS0112"],
    model: "ZK-EU-2U",
    vendor: "Moes",
    description: "Zigbee 3.0 dual USB wireless socket plug",
    endpoints: |device| #{ l1: 1, l2: if device.get_endpoint(2) != () { 2 } else { 7 } },
    multi_endpoint: true,

    extend: [
        on_off(#{ endpoint_names: ["l1", "l2"] }),
    ],
});
