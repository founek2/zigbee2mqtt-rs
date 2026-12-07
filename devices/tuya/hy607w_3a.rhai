// Tuya HY607W-3A — Thermostat for gas boiler
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "HY607W-3A").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_khah2lkr" },
    ],
    model: "HY607W-3A",
    vendor: "Tuya",
    description: "Thermostat for gas boiler",

    exposes: [
        e::climate().with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 5, 35, 0.5, access::STATE_SET),
        e::enum_("mode_state", access::STATE_SET, ["manual", "auto", "temp_override"]).with_description("Thermostat mode: manual, auto, or temp_override"),
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("ON/OFF thermostat"),
        e::enum_("running_state", access::STATE, ["idle", "heat"]).with_description("State of heating"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [16, "local_temperature", "divideBy10"],
            [50, "occupied_heating_setpoint", "divideBy10"],
            [125, "state", "onOff"],
            [128, "mode_state", #{ from: |v, meta| {
                let b = switch type_of(v) { "array" => if v.len() > 0 { v[0] } else { () }, "i64" => v, _ => () };
                switch b { 0 => "manual", 1 => "auto", 3 => "temp_override" }
            }, to: |v, meta| {
                if type_of(v) != "string" { return (); }
                let n = switch v { "manual" => 0, "auto" => 1, "temp_override" => 3 };
                if n == () { () } else { [n] }
            } }],
            [102, "running_state", #{ from: |v, meta| if v == true { "heat" } else { "idle" } }],
        ]),
    ],
});
