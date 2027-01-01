// NodOn SEM-4-1-00 — Energy monitoring sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SEM-4-1-00").

device(#{
    zigbee_model: ["SEM-4-1-00"],
    model: "SEM-4-1-00",
    vendor: "NodOn",
    description: "Energy monitoring sensor",
    version: "0.0.1",
    ota: true,

    exposes: [
        e::enum_("energy_reset", access::SET, ["reset"]).with_description("Reset all energy counters to 0").with_category("config"),
    ],
    to_zigbee: [#{ key: ["energy_reset"],
           // genBasic resetFactDefault resets the cluster attributes (the energy counters), not
           // the network membership, bindings or reporting
           convert_set: |key, value, meta| #{ actions: [zcl::command("genBasic", "resetFactDefault", #{})], state: #{} } }],

    extend: [
        identify(),
        electricity_meter(#{ voltage: #{ min: 30, max: 3600, change: 2300 }, current: #{ min: 10, max: 3600, change: 100 }, power: #{ min: 10, max: 3600, change: 250 }, ac_frequency: #{ min: 30, max: 3600, change: 500 }, produced_energy: #{ min: 300, max: 3600, change: 10 }, energy: #{ min: 300, max: 3600, change: 10 }, apparent_power: #{ min: 10, max: 3600, change: 250 }, power_factor: true }),
    ],
});
