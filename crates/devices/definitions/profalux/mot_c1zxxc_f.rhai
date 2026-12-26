// Profalux MOT-C1ZxxC/F — Cover
// Port of the zigbee-herdsman-converters definition (src/devices/profalux.ts, "MOT-C1ZxxC/F").

device(#{
    zigbee_model: ["MOT-C1Z06C\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", "MOT-C1Z10C\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", "MOT-C1Z20C\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", "MOT-C1Z30C\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", "MOT-C1Z06F\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", "MOT-C1Z10F\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", "MOT-C1Z20F\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", "MOT-C1Z30F\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", "MOT-C2Z10\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", "MOT-C2Z10"],
    model: "MOT-C1ZxxC/F",
    vendor: "Profalux",
    description: "Cover",
    white_label: [
        #{ vendor: "Profalux", model: "MOT-C2Z10", fingerprint: [#{ model_id: "MOT-C2Z10\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000" }] },
    ],
    endpoints: #{ "default": 2 },

    // The motor's cover type is set with its remote: 0 a hard cover (2xF up + down), 1 a cover with
    // tilt (BSO, 2xF stop + up), 2 a soft cover (store, 2xF stop + down).
    exposes: |device, options| {
        if is_dummy_device(device) || cluster_attribute_value(device.get_endpoint(2), "manuSpecificProfalux1", "motorCoverType") == 1 {
            [e::cover_position_tilt()]
        } else {
            [e::cover_position()]
        }
    },

    from_zigbee: [fz::command_cover_close(), fz::command_cover_open(), fz::cover_position_tilt()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    extend: [
        custom_cluster("manuSpecificProfalux1", 64545, #{ "motorCoverType": #{ id: 0, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4368 }),
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: false, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
    ],

    configure: [
        zcl::optional(zcl::read("manuSpecificProfalux1", ["motorCoverType"], #{ endpoint: 2 })),
        zcl::bind("closuresWindowCovering", #{ endpoint: 2 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 2 }),
        zcl::computed(|meta| {
            // the cover type the read put in the cache
            if cluster_attribute_value(meta.device.get_endpoint(2), "manuSpecificProfalux1", "motorCoverType") != 1 { return []; }
            [zcl::report("closuresWindowCovering", "currentPositionTiltPercentage", 1, 65000, 1, #{ endpoint: 2 })]
        }),
    ],
});
