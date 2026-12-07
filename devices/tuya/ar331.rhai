// Tuya AR331 — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "AR331").

// trv603ScheduleConverter(dayNumber): 4 transitions "HH:MM/temp" of 4 bytes after the day byte
fn schedule_from() {
    |v, meta| {
        if type_of(v) != "array" || v.len() < 17 { return (); }
        let schedule = "";
        for i in [1, 5, 9, 13] {
            let hh = v[i];
            let mm = v[i + 1];
            if hh > 23 || mm > 59 { return (); }
            let t = (v[i + 2] << 8) | v[i + 3];
            let entry = `${if hh < 10 { "0" } else { "" }}${hh}:${if mm < 10 { "0" } else { "" }}${mm}/${t / 10}.${t % 10}`;
            schedule += if schedule == "" { entry } else { " " + entry };
        }
        schedule
    }
}
fn schedule_to(day) {
    |v, meta| {
        let parts = v.split(" ");
        let buf = buffer::alloc(17);
        buf[0] = day;
        for index in 0..parts.len() {
            if index >= 4 { break; }
            let fields = parts[index].split("/");
            let time = fields[0].split(":");
            let offset = 1 + index * 4;
            let temp = math_round(parse_float(fields[1]) * 10.0).to_int();
            buf[offset] = parse_int(time[0]) & 0xff;
            buf[offset + 1] = parse_int(time[1]) & 0xff;
            buf[offset + 2] = (temp >> 8) & 0xff;
            buf[offset + 3] = temp & 0xff;
        }
        buf
    }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_noixx2uz" },
    ],
    model: "AR331",
    vendor: "Tuya",
    description: "Thermostatic radiator valve",

    exposes: [
        e::battery(),
        e::child_lock(),
        e::climate().with_preset(["auto", "manual", "leave"], "Mode of this device (similar to system_mode)").with_setpoint("current_heating_setpoint", 5, 40, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_system_mode(["heat"], access::STATE, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        e::text("schedule_monday", access::STATE_SET).with_description("Schedule for monday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_tuesday", access::STATE_SET).with_description("Schedule for tuesday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_wednesday", access::STATE_SET).with_description("Schedule for wednesday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_thursday", access::STATE_SET).with_description("Schedule for thursday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_friday", access::STATE_SET).with_description("Schedule for friday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_saturday", access::STATE_SET).with_description("Schedule for saturday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_sunday", access::STATE_SET).with_description("Schedule for sunday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [2, "preset", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1), "leave": tuya::enum_(2) } }],
            [3, "running_state", #{ lookup: #{ "idle": tuya::enum_(0), "heat": tuya::enum_(1) } }],
            [4, "current_heating_setpoint", #{ from: #{ divide_by: 10 }, to: |v, meta| {
                let n = v;
                if n < 5 { n = 5; }
                if meta.state.preset == "leave" && n > 15 { n = 15; }
                math_round(n * 10.0)
            } }],
            [5, "local_temperature", #{ from: |v, meta| (if v > 32767 { v - 65536 } else { v }) / 10.0, to: |v, meta| math_round(v * 10.0) }],
            [6, "battery", "raw"],
            [7, "child_lock", #{ lookup: #{ "LOCK": false, "UNLOCK": true } }],
            [28, "schedule_monday", #{ from: schedule_from(), to: schedule_to(1) }],
            [29, "schedule_tuesday", #{ from: schedule_from(), to: schedule_to(2) }],
            [30, "schedule_wednesday", #{ from: schedule_from(), to: schedule_to(3) }],
            [31, "schedule_thursday", #{ from: schedule_from(), to: schedule_to(4) }],
            [32, "schedule_friday", #{ from: schedule_from(), to: schedule_to(5) }],
            [33, "schedule_saturday", #{ from: schedule_from(), to: schedule_to(6) }],
            [34, "schedule_sunday", #{ from: schedule_from(), to: schedule_to(7) }],
        ]),
    ],
});
