// ShinaSystem PMM-300Z2 — SiHAS energy monitor
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "PMM-300Z2").

device(#{
    zigbee_model: ["PMM-300Z2"],
    model: "PMM-300Z2",
    vendor: "ShinaSystem",
    description: "SiHAS energy monitor",
    ota: true,

    exposes: |device, options| {
        let exposes = [
        ];
        if is_dummy_device(device) || device.app_version >= 8 {
            exposes += [
                e::produced_energy().with_access(access::STATE_GET),
                e::enum_("ct_direction", access::ALL, ["Auto", "Manual(Forward)", "Manual(Reverse)"]).with_description("Auto (Default): All measured power and energy values are treated as positive regardless of CT installation direction, And there is only energy consumption, not produced energy. And Manual additionally displays produced energy(e.g. when solar power is installed, set it manually). And it displays energy consumption and production according to the manual forward/reverse settings."),
            ];
        }
        exposes
    },

    from_zigbee: [
        // fzLocal.ct_direction: attribute 0x9001 of seMetering
        #{ cluster: "seMetering", types: ["readResponse"],
           convert: |msg, meta| {
               let value = msg.data["36865"];
               if value == () { return (); }
               #{ ct_direction: get_from_lookup(value, #{ "0": "Auto", "1": "Manual(Forward)", "2": "Manual(Reverse)" }) }
           } },
        extend(#{ from_zigbee: [#{ cluster: "haElectricalMeasurement", types: ["attributeReport"], options: [e::no_occupancy_since_false()], convert: |msg, meta| () }], responders: [#{ cluster: "haElectricalMeasurement", types: ["attributeReport"], respond: |msg, meta| { let d = meta.device; if ((d.model_id == "PMM-300Z3" && d.app_version >= 9) || (d.model_id == "PMM-300Z2" && d.app_version >= 8)) && js_truthy(msg.data.rmsCurrent) { [zcl::optional(zcl::read("seMetering", ["currentSummReceived"], #{ endpoint: msg.endpoint }))] } else { [] } } }] }),
    ],
    to_zigbee: [
        // tzLocal.ct_direction
        #{ key: ["ct_direction"],
           convert_set: |key, value, meta| #{
               actions: [zcl::write("seMetering", 0x9001, "uint8", get_from_lookup(value, #{ "Auto": 0, "Manual(Forward)": 1, "Manual(Reverse)": 2 }))],
               state: #{ ct_direction: value },
           },
           convert_get: |key, meta| [zcl::read("seMetering", [0x9001])] },
    ],

    extend: [
        electricity_meter(#{ power: #{ cluster: "metering" }, ac_frequency: #{ multiplier: 1, divisor: 10 }, power_factor: true }),
        temperature(),
    ],

    configure: [
        // ct direction (seMetering 0x9001) exists from application version 8
        zcl::computed(|meta| if meta.device.app_version >= 8 { [zcl::read("seMetering", [0x9001], #{ endpoint: 1 })] } else { [] }),
    ],
});
