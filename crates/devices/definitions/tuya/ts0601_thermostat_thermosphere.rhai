// Tuya TS0601_thermostat_thermosphere — ThermoSphere thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_thermostat_thermosphere").

const DAYS = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];

// herdsman's thermosphereScheduleDatapoints: datapoint 16 is a day bitmask followed by
// [slot, hour, minute, temperature (2 bytes)] per transition; a report changes the transitions
// it names of each day in the mask
fn schedule_from() {
    #{ from: |v, meta| {
        let result = #{};
        for (day, i) in global::DAYS {
            if (v[0] & (1 << i)) == 0 {
                continue;
            }
            let key = `schedule_${day}`;
            let current = meta.state[key];
            let transitions = (if current == () { "00:00/16.0 00:00/16.0 00:00/16.0 00:00/16.0" } else { current }).split(" ");
            let o = 1;
            while o + 4 < v.len() && v[o] < 4 {
                let temperature = to_fixed(((v[o + 3] << 8) | v[o + 4]) / 10.0, 1);
                transitions[v[o]] = `${js_string(v[o + 1]).pad_start(2, "0")}:${js_string(v[o + 2]).pad_start(2, "0")}/${temperature}`;
                o += 5;
            }
            result[key] = transitions.reduce(|s, t, n| if n == 0 { t } else { `${s} ${t}` }, "");
        }
        result
    } }
}

// the day's schedule sent as one transition per message: `[1 << day, slot, hour, minute, temp]`
fn schedule_to(i) {
    #{ to: |v, meta| {
        let data = tuya::schedule_day_to(v);
        let actions = [];
        for slot in 0..4 {
            let payload = [1 << i, slot] + data.extract(1 + slot * 4, 4).to_array();
            actions.push(tuya::send_dp(16, tuya::DP_RAW, buffer::from(payload)));
        }
        actions
    } }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ha0vwoew" },
    ],
    model: "TS0601_thermostat_thermosphere",
    vendor: "Tuya",
    description: "ThermoSphere thermostat",

    exposes: [
        e::climate().with_system_mode(["off", "auto"], access::STATE_SET, "Whether the thermostat is turned on or off").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device"),
        e::enum_("sensor_mode", access::STATE_SET, ["room_temperature", "floor_temperature", "room_with_floor_limit"]).with_description("What type of sensor are you using to measure the temperature of the floor?"),
        e::binary("adaptive_start", access::STATE_SET, "ON", "OFF").with_description("Preheat the room to the desired temperature before the scheduled start time."),
        e::numeric("max_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Maximum temperature (default: 35 ºC)").with_value_min(5).with_value_max(35).with_value_step(0.5),
        e::numeric("min_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Minimum temperature limit for frost protection. Turns the thermostat on regardless of setpoint if the temperature drops below this.").with_value_min(1).with_value_max(5),
        e::enum_("boost", access::STATE_SET, ["ON", "OFF"]).with_description("Override the schedule and boost at the current temperature until turned off"),
        e::numeric("display_brightness", access::STATE_SET).with_description("Brightness of the display when in use").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("holiday_start_stop", access::STATE_SET).with_description("Set the number of days of holiday, this will start immediately.").with_value_min(0).with_value_max(99),
        e::numeric("holiday_temperature", access::STATE_SET).with_unit("°C").with_description("Holiday temperature").with_value_min(5).with_value_max(35),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("Turning on will keep heating at the minimum temperature limit"),
        e::numeric("switch_delay", access::STATE_SET).with_unit("s").with_description("How long to wait between making a change and it taking effect").with_value_min(10).with_value_max(90).with_value_step(10),
        e::numeric("power_rating", access::STATE_SET).with_unit("W").with_description("How much power is the underfloor heating rated to. Entering a value will allow the Thermostat to record a value of power usage that can be checked under settings on the physical Thermostat").with_value_min(0).with_value_max(4500).with_value_step(100),
        e::binary("open_window_active", access::STATE_SET, "ON", "OFF").with_description("When active the heating will cut off if an Open Window is detected"),
        e::numeric("open_window_sensing_time", access::STATE_SET).with_unit("minutes").with_description("The duration that the drop in temperature needs to occur over").with_value_min(1).with_value_max(30).with_value_step(1),
        e::numeric("open_window_drop_limit", access::STATE_SET).with_unit("C").with_description("The drop in ambient room temperature that will trigger an open window warning").with_value_min(2).with_value_max(4).with_value_step(1),
        e::numeric("open_window_off_time", access::STATE_SET).with_unit("minutes").with_description("The length of time the drop in temperature must be consistent for to turn the heating off").with_value_min(10).with_value_max(60).with_value_step(5),
    ] + DAYS.map(|day| e::text(`schedule_${day}`, access::STATE_SET).with_description(`Schedule for ${day}, example: "06:00/19.0 09:00/16.0 16:00/25.0 23:30/16.0"`)),
    publish_duplicate_transaction: true,

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "off": false, "auto": true } }],
            [2, "current_heating_setpoint", "divideBy10"],
            [4, "boost", #{ lookup: #{ "OFF": tuya::enum_(1), "ON": tuya::enum_(2) } }],
            [18, "open_window_active", #{ lookup: #{ "OFF": false, "ON": true } }],
            [40, "open_window_sensing_time", #{ divide_by: 1 }],
            [45, "open_window_drop_limit", "divideBy10"],
            [47, "open_window_off_time", #{ divide_by: 1 }],
            [37, "adaptive_start", #{ lookup: #{ "OFF": false, "ON": true } }],
            [38, "local_temperature", "divideBy10"],
            [39, "max_temperature_limit", "divideBy10"],
            [41, "holiday_start_stop", #{ divide_by: 1 }],
            [42, "holiday_temperature", "divideBy10"],
            [43, "sensor_mode", #{ lookup: #{ "room_temperature": tuya::enum_(0), "floor_temperature": tuya::enum_(1), "room_with_floor_limit": tuya::enum_(2) } }],
            [50, "power_rating", #{ divide_by: 1 }],
            [52, "frost_protection", #{ lookup: #{ "OFF": false, "ON": true } }],
            [53, "min_temperature_limit", "divideBy10"],
            [54, "switch_delay", #{ divide_by: 1 }],
            [55, "display_brightness", #{ divide_by: 1 }],
            [16, (), schedule_from()],
        ] + DAYS.map(|day, i| [16, `schedule_${day}`, schedule_to(i)])),
    ],
});
