// Sunricher SR-2421-Z2D8C — Zigbee to DALI controller
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, sunricherDaliController()).
// A light per DALI channel the controller reports: endpoints 1 to 8 whose device ID is a dimmable
// (0x0101) or a color temperature (0x010c) light, named l1 to l8.

// sunricherDaliEnabledEndpoints(device)
fn dali_endpoints(device) {
    device.endpoints.filter(|ep| ep.id >= 1 && ep.id <= 8 && (ep.device_id == 0x0101 || ep.device_id == 0x010c))
}

device(#{
    fingerprint: [
        #{ type: "Router", model_id: "Light", manufacturer_id: 4644, manufacturer_name: "Sunricher", priority: 1 },
    ],
    model: "SR-2421-Z2D8C",
    vendor: "Sunricher",
    description: "Zigbee to DALI controller",
    multi_endpoint: true,

    // sunricherDaliEndpoint(device)
    endpoints: |device| dali_endpoints(device).map(|ep| [`l${ep.id}`, ep.id]),

    // sunricherDaliExposes(device): herdsman's dummy device has all eight, with color temperature
    exposes: |device, options| {
        let channels = if is_dummy_device(device) {
            [1, 2, 3, 4, 5, 6, 7, 8].map(|id| #{ id: id, device_id: 0x010c })
        } else {
            dali_endpoints(device)
        };
        channels.map(|ep| {
            let light = e::light().with_brightness();
            if ep.device_id == 0x010c {
                light = light.with_color_temp([150, 500]);
            }
            light.with_endpoint(`l${ep.id}`)
        })
    },

    from_zigbee: [fz::on_off(), fz::brightness(), fz::level_config(), fz::color_colortemp()],
    to_zigbee: [
        tz::light_onoff_brightness().with_endpoints(["l1", "l2", "l3", "l4", "l5", "l6", "l7", "l8"]),
        tz::ignore("transition"),
        tz::level_config(),
        tz::ignore("rate"),
        tz::light_brightness_move(),
        tz::light_brightness_step(),
        tz::light_colortemp(),
        tz::light_colortemp_move(),
        tz::light_colortemp_step(),
        tz::light_color_mode(),
        tz::light_color_options(),
    ],

    configure: [zcl::computed(|meta| {
        let actions = [];
        for ep in dali_endpoints(meta.device) {
            let color_temp = ep.device_id == 0x010c;
            let options = #{ endpoint: ep.id };
            actions += [zcl::bind("genOnOff", options), zcl::bind("genLevelCtrl", options)];
            if color_temp { actions.push(zcl::bind("lightingColorCtrl", options)); }
            // sunricherDaliReadInitialState(endpoint)
            actions += [zcl::read("genOnOff", ["onOff"], options), zcl::read("genLevelCtrl", ["currentLevel"], options)];
            if color_temp { actions.push(zcl::read("lightingColorCtrl", ["colorMode", "colorTemperature"], options)); }
        }
        actions
    })],
});
