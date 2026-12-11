// ShinaSystem PMM-300Z3 — SiHAS 3phase energy monitor
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "PMM-300Z3").

device(#{
    zigbee_model: ["PMM-300Z3"],
    model: "PMM-300Z3",
    vendor: "ShinaSystem",
    description: "SiHAS 3phase energy monitor",
    ota: true,

    exposes: |device, options| {
        let exposes = [
        ];
        if is_dummy_device(device) || device.app_version >= 9 {
            exposes += [
                e::produced_energy().with_access(access::STATE_GET),
            ];
        }
        exposes
    },

    from_zigbee: [extend(#{ from_zigbee: [#{ cluster: "haElectricalMeasurement", types: ["attributeReport"], options: [e::no_occupancy_since_false()], convert: |msg, meta| () }], responders: [#{ cluster: "haElectricalMeasurement", types: ["attributeReport"], respond: |msg, meta| { let d = meta.device; if ((d.model_id == "PMM-300Z3" && d.app_version >= 9) || (d.model_id == "PMM-300Z2" && d.app_version >= 8)) && js_truthy(msg.data.rmsCurrent) { [zcl::optional(zcl::read("seMetering", ["currentSummReceived"], #{ endpoint: msg.endpoint }))] } else { [] } } }] })],

    extend: [
        electricity_meter(#{ power: #{ cluster: "metering" }, ac_frequency: #{ multiplier: 1, divisor: 10 }, power_factor: true }),
        temperature(),
    ],
});
