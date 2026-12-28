// Nova Digital SA-T2 — Safira smart socket - 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SA-T2").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_z1kba38n" },
    ],
    model: "SA-T2",
    vendor: "Nova Digital",
    description: "Safira smart socket - 2 gang",
    multi_endpoint: true,

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        tuya::on_off(#{ power_outage_memory: true, child_lock: true, on_off_countdown: true, endpoints: ["l1", "l2"] }),
        // Two hardware revisions share this fingerprint. Only the one that has seMetering (0x0702)
        // on endpoint 1 supports indicator_mode, the other answers UNSUPPORTED_ATTRIBUTE.
        // The metering revision always reports 0 for voltage/current/power, so no metering is exposed.
        extend(#{
            from_zigbee: [tuya::fz_indicator_mode()],
            to_zigbee: [tuya::tz_backlight_indicator_mode_1()],
            exposes: |device, options| {
                if is_dummy_device(device) || device.endpoints.some(|ep| ep.id == 1 && 0x0702 in ep.input_clusters) {
                    [tuya::exposes::indicator_mode()]
                } else {
                    []
                }
            },
        }),
    ],
});
