// batteryRotaryDimmer(...endpointsIds) of herdsman's src/devices/aurora_lighting.ts: the battery
// rotary dimmers, one gang per endpoint

// disableBatteryRotaryDimmerReporting: the device also reports on / off and brightness with each
// command it sends; a maximum interval of 0xFFFF turns that off
fn disable_reporting(endpoint) {
    [
        zcl::report("genLevelCtrl", "currentLevel", 1, 0xffff, 1, #{ endpoint: endpoint }),
        zcl::report("genOnOff", "onOff", 0, 0xffff, 0, #{ endpoint: endpoint }),
    ]
}

// the battery is only reported on the first endpoint
fn configure(endpoints) {
    let steps = [
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: endpoints[0] }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: endpoints[0] }),
    ];
    for ep in endpoints {
        for cluster in ["genIdentify", "genOnOff", "genLevelCtrl", "lightingColorCtrl"] {
            steps.push(zcl::bind(cluster, #{ endpoint: ep }));
        }
        steps += disable_reporting(ep);
    }
    steps
}

// The dimmers seem to lose their reportings when they announce themselves again (about every
// 6 hours): each endpoint gets the reporting turned off again (dimmer endpoints 1 and 2 only),
// then its configured reportings (as recorded by then) again. The first failure ends it (and
// is logged as the handler's).
fn extend_rotary() {
    extend(#{
        on_event: [#{ events: ["deviceAnnounce"], actions: |event, meta| {
            let steps = [];
            for ep in meta.device.endpoints {
                if ep.id == 1 || ep.id == 2 { steps += disable_reporting(ep.id); }
                steps.push(zcl::restore_reporting(ep.id));
            }
            [zcl::attempt(steps, [zcl::rethrow()])]
        } }],
    })
}
