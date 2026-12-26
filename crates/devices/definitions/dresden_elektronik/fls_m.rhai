// Dresden Elektronik FLS-M — Universal LED controller (dynamic endpoints)
// Port of the zigbee-herdsman-converters definition (src/devices/dresden_elektronik.ts, "FLS-M").
// A light per endpoint (`light_<id>`): with color and temperature when it has
// `lightingColorCtrl`, with brightness when it has `genLevelCtrl`.

fn has(ep, cluster) { cluster in ep.input_clusters }

device(#{
    zigbee_model: ["FLS-M"],
    model: "FLS-M",
    vendor: "Dresden Elektronik",
    description: "Universal LED controller (dynamic endpoints)",
    // `meta.supportsEnhancedHue = () => false`
    supports_enhanced_hue: false,
    ota: true,
    endpoints: |device| {
        let names = #{};
        for ep in device.endpoints ?? [] {
            if has(ep, 0x0006) || has(ep, 0x0008) || has(ep, 0x0300) { names[`light_${ep.id}`] = ep.id; }
        }
        names
    },

    exposes: |device, options| {
        let exposes = [];
        for ep in device.endpoints ?? [] {
            let name = `light_${ep.id}`;
            if has(ep, 0x0300) {
                exposes.push(e::light().with_color(["hs"]).with_brightness().with_color_temp([140, 625]).with_endpoint(name));
            } else if has(ep, 0x0008) {
                exposes.push(e::light().with_brightness().with_endpoint(name));
            }
        }
        exposes
    },

    from_zigbee: [fz::on_off(), fz::brightness(), fz::color_colortemp()],
    to_zigbee: [tz::light_onoff_brightness(), tz::ignore("transition"), tz::light_color(), tz::light_colortemp()],

    configure: [
        // each endpoint binds its light's richest cluster
        zcl::computed(|meta| {
            let steps = [];
            for ep in meta.device.endpoints {
                let cluster = if has(ep, 0x0300) { "lightingColorCtrl" } else if has(ep, 0x0008) { "genLevelCtrl" } else if has(ep, 0x0006) { "genOnOff" } else { () };
                if cluster != () { steps.push(zcl::bind(cluster, #{ endpoint: ep.id })); }
            }
            steps
        }),
    ],
});
