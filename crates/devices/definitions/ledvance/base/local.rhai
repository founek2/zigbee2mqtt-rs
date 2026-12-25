// Extends local to herdsman's src/devices/ledvance.ts

// ledvance.silenceDivisorReporting: the plugs report their divisors and multipliers by default;
// a minimum of 1 s and a maximum of 0xFFFF quiets them (m.setupAttributes on each endpoint with
// haElectricalMeasurement: a bind, then the reporting in chunks of 4). A failure is ignored:
// the configure never fails over an optimization.
fn silence_divisor_reporting() {
    let items = ["acPowerDivisor", "acPowerMultiplier", "acCurrentDivisor", "acCurrentMultiplier", "acVoltageDivisor", "acVoltageMultiplier"]
        .map(|a| #{ attribute: a, min: 1, max: 0xffff, change: 1 });
    extend(#{
        configure: [zcl::attempt([zcl::computed(|meta| {
            let steps = [];
            for ep in meta.device.endpoints.filter(|ep| 0x0b04 in ep.input_clusters) {
                steps.push(zcl::bind("haElectricalMeasurement", #{ endpoint: ep.id }));
                steps.push(zcl::report("haElectricalMeasurement", items.extract(0, 4), #{ endpoint: ep.id }));
                steps.push(zcl::report("haElectricalMeasurement", items.extract(4), #{ endpoint: ep.id }));
            }
            steps
        })])],
    })
}
