// Schneider Electric MEG5113-0300/MEG5165-0000 — Merten MEG5165 PlusLink Shutter insert with Merten Wiser System M Push Button (1fold)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "MEG5113-0300/MEG5165-0000").

device(#{
    zigbee_model: ["1GANG/SHUTTER/1"],
    model: "MEG5113-0300/MEG5165-0000",
    vendor: "Schneider Electric",
    description: "Merten MEG5165 PlusLink Shutter insert with Merten Wiser System M Push Button (1fold)",
    ota: true,

    exposes: [
        e::cover().with_position().with_tilt(),
        e::numeric("lift_duration", access::STATE_SET).with_unit("s").with_description("Duration of lift").with_value_min(0).with_value_max(300),
    ],

    from_zigbee: [fz::cover_position_tilt(#{ cover_inverted: true }), fz::command_cover_close(), fz::command_cover_open(), fz::command_cover_stop()],
    to_zigbee: [
        tz::cover_position_tilt(#{ cover_inverted: true }),
        tz::cover_state(),
        #{ key: ["lift_duration"],
           // manufacturer SCHNEIDER_ELECTRIC
           convert_set: |key, value, meta| #{
               actions: [zcl::write("closuresWindowCovering", 57344, "uint16", value, #{ manufacturer_code: 4190 })],
               state: #{ lift_duration: value },
           } },
    ],

    configure: [
        // const endpoint = device.getEndpoint(1) || device.getEndpoint(5)
        zcl::computed(|meta| {
            let endpoint = if meta.device.endpoints.some(|ep| ep.id == 1) { 1 } else { 5 };
            [
                zcl::bind("closuresWindowCovering", #{ endpoint: endpoint }),
                reporting::current_position_lift_percentage(#{ endpoint: endpoint }),
            ]
        }),
    ],
});
