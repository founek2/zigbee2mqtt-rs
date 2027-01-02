// Tuya TS0601_smart_human_presence_sensor_1 — Smart Human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_smart_human_presence_sensor_1").
// legacy.fz/tz.tuya_smart_human_presense_sensor in Rhai: the first datapoint of a message. The
// settings are sent as legacy.ts encodes a number, which cuts the text of a fraction such as
// 0.15 * 100 = 15.000000000000002.

const SELF_TEST = ["checking", "check_success", "check_failure", "others", "comm_fault", "radar_fault"];

// `lookup[value]` of a lookup keyed 0, 1, ..: `()` (undefined) for another value
fn lookup(names, value) { if type_of(value) == "i64" && value >= 0 && value < names.len() { names[value] } else { () } }

// `{[key]: value}`, without the key when the value is undefined
fn payload(key, value) { let result = #{}; if value != () { result[key] = value; } result }

fn send_value(dp, value) { tuya::send_dp(dp, tuya::DP_VALUE, value, #{ legacy: true }) }

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ikvncluo" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_lyetpprm" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_jva8ink8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_xpq2rzhq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_holel4dk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_xpq2rzhq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wukb7rhc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_xsm7l9xa" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ztc6ggyl" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ztc6ggyl" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_sgpeacqp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_fwondbzy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_fwondbzy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_fwondbzy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_xpq2rzhq" },
        // The IDs below are from ZHA (zhaquirks/tuya/tuya_motion.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ar0slwnd" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_mrf6vtua" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_sfiy5tfs" },
    ],
    model: "TS0601_smart_human_presence_sensor_1",
    vendor: "Tuya",
    description: "Smart Human presence sensor",
    white_label: [
        #{ vendor: "Tuya", model: "ZY-M100-L", description: "Ceiling human breathe sensor", fingerprint: [#{ manufacturer_name: "_TZE204_ztc6ggyl" }] },
        #{ vendor: "Moes", model: "ZSS-QY-HP", description: "Human presence sensor", fingerprint: [#{ manufacturer_name: "_TZE204_fwondbzy" }, #{ manufacturer_name: "_TZE284_fwondbzy" }, #{ manufacturer_name: "_TZE284_xpq2rzhq" }, #{ manufacturer_name: "_TZE28C1000000_fwondbzy" }] },
    ],

    exposes: [
        e::illuminance(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::numeric("target_distance", access::STATE).with_unit("m").with_description("Distance to target"),
        e::numeric("radar_sensitivity", access::STATE_SET).with_description("sensitivity of the radar").with_value_min(0).with_value_max(9).with_value_step(1),
        e::numeric("minimum_range", access::STATE_SET).with_unit("m").with_description("Minimum range").with_value_min(0).with_value_max(9.5).with_value_step(0.15),
        e::numeric("maximum_range", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(0).with_value_max(9.5).with_value_step(0.15),
        e::numeric("detection_delay", access::STATE_SET).with_unit("s").with_description("Detection delay").with_value_min(0).with_value_max(10).with_value_step(0.1),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(0).with_value_max(1500).with_value_step(1),
        e::enum_("self_test", access::STATE, ["checking", "check_success", "check_failure", "others", "comm_fault", "radar_fault"]).with_description("Self_test, possible results: checking, check_success, check_failure, others, comm_fault, radar_fault."),
    ],

    from_zigbee: [
        #{ cluster: "manuSpecificTuya", types: ["commandDataResponse", "commandDataReport"],
           convert: |msg, meta| {
               let dp_value = msg.data.dpValues[0];
               let value = tuya::dp_value(dp_value);
               switch dp_value.dp {
                   1 => payload("presence", lookup([false, true], value)),
                   2 => #{ radar_sensitivity: value },
                   3 => #{ minimum_range: value / 100.0 },
                   4 => #{ maximum_range: value / 100.0 },
                   9 => #{ target_distance: value / 100.0 },
                   101 => #{ detection_delay: value / 10.0 },
                   102 => #{ fading_time: value / 10.0 },
                   104 => #{ illuminance: value },
                   // not recognized
                   103 => #{ cli: value },
                   6 => payload("self_test", lookup(global::SELF_TEST, value)),
               }
           } },
    ],
    to_zigbee: [
        #{ key: ["radar_sensitivity", "minimum_range", "maximum_range", "detection_delay", "fading_time"],
           convert_set: |key, value, meta| {
               switch key {
                   "radar_sensitivity" => send_value(2, value),
                   "minimum_range" => send_value(3, value * 100),
                   "maximum_range" => send_value(4, value * 100),
                   "detection_delay" => send_value(101, value * 10),
                   "fading_time" => send_value(102, value * 10),
               }
           } },
    ],
});
