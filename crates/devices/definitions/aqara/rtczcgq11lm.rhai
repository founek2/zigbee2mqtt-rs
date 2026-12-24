// Aqara RTCZCGQ11LM — Presence sensor FP1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "RTCZCGQ11LM").

import "presence";

fn options() { #{ manufacturer_code: lumi::MANUFACTURER_CODE } }

// lumi.fromZigbee.lumi_presence_region_events: `region_<id>_<event>`
fn fz_region_events() {
    #{ cluster: "manuSpecificLumi", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let value = msg.data["337"];
           if value == () { return #{}; }
           if type_of(value) != "array" || value.len() < 2 {
               log_warning(`Action: Unrecognized payload structure '${json_stringify(value)}'`);
               return #{};
           }
           let event = switch value[1] { 1 => "enter", 2 => "leave", 4 => "occupied", 8 => "unoccupied" };
           if event == () {
               log_warning(`Action: Unknown region event type "${value[1]}"`);
               return #{};
           }
           #{ action: `region_${value[0]}_${event}` }
       } }
}

// lumi.toZigbee.lumi_monitoring_mode, lumi_approach_distance
fn tz_lookup(name, attribute, lookup) {
    #{ key: [name],
       convert_set: |key, value, meta| {
           assert_string(value, key);
           let wanted = value.to_lower();
           let state = #{};
           state[key] = wanted;
           #{ actions: [zcl::write("manuSpecificLumi", attribute, "uint8", get_from_lookup(wanted, lookup), options())], state: state }
       },
       convert_get: |key, meta| zcl::read("manuSpecificLumi", [attribute], options()) }
}

fn is_between(value, min, max) { is_number(value) && value >= min && value <= max }

fn is_zone(zone) { type_of(zone) == "map" && is_between(zone.x, 1, 4) && is_between(zone.y, 1, 7) }

// parseAqaraFp1RegionUpsertInput / parseAqaraFp1RegionDeleteInput: the reason a value is refused
fn refused(value, with_zones) {
    if type_of(value) != "map" && type_of(value) != "array" { return "NOT_OBJECT"; }
    if type_of(value) == "array" || !is_between(value.region_id, 1, 10) { return "INVALID_REGION_ID"; }
    if !with_zones { return (); }
    if type_of(value.zones) != "array" || value.zones.is_empty() { return "ZONES_LIST_EMPTY"; }
    for zone in value.zones { if !is_zone(zone) { return "INVALID_ZONES"; } }
    ()
}

fn warn_refused(reason, value) {
    log_warning(`Encountered an error (${reason}) while parsing configuration commands (input: ${json_stringify(value)})`);
    #{}
}

fn write_region(bytes) { zcl::write("manuSpecificLumi", 0x0150, "octet_str", bytes, options()) }

// Creates a region, or replaces one: a command that modifies it would stop its events.
// The 7 rows of 4 zones are half a byte each.
fn tz_region_upsert() {
    #{ key: ["region_upsert"],
       convert_set: |key, value, meta| {
           let reason = refused(value, true);
           if reason != () { return warn_refused(reason, value); }
           let bytes = buffer::from([1, value.region_id, 0, 0, 0, 0, 0xff]);
           for zone in value.zones {
               let row = zone.y.to_int() - 1;
               bytes[2 + row / 2] |= (1 << (zone.x.to_int() - 1)) << (if row % 2 == 1 { 4 } else { 0 });
           }
           let regions = other_regions(meta.state.configured_regions, value.region_id);
           let zones = value.zones;
           zones.sort(|a, b| if a.y != b.y { a.y - b.y } else { a.x - b.x });
           regions.push(#{ id: value.region_id, zones: zones });
           #{ actions: [write_region(bytes)], state: #{ configured_regions: summary(regions) } }
       } }
}

fn tz_region_delete() {
    #{ key: ["region_delete"],
       convert_set: |key, value, meta| {
           let reason = refused(value, false);
           if reason != () { return warn_refused(reason, value); }
           #{ actions: [write_region(buffer::from([3, value.region_id, 0, 0, 0, 0, 0]))],
              state: #{ configured_regions: summary(other_regions(meta.state.configured_regions, value.region_id)) } }
       } }
}

fn other_regions(configured, id) {
    let regions = [];
    for region in configured_regions(configured) { if region.id != id { regions.push(region); } }
    regions
}

// parseConfiguredPresenceRegions: the state as older versions had it (a list, also as JSON text)
// or the summary
fn configured_regions(value) {
    if type_of(value) == "array" { return regions_of_list(value); }
    if type_of(value) != "string" { return []; }
    let parsed = ();
    try { parsed = #{ value: parse_json(value) }; } catch {}
    if parsed == () { regions_of_summary(value) } else { regions_of_list(parsed.value) }
}

fn regions_of_list(list) {
    if type_of(list) != "array" { return []; }
    let regions = [];
    for region in list {
        if type_of(region) != "map" || !is_number(region.region_id) || type_of(region.zones) != "array" { continue; }
        let valid = true;
        for zone in region.zones {
            if type_of(zone) != "map" || !is_number(zone.x) || !is_number(zone.y) { valid = false; }
        }
        if valid { regions.push(#{ id: region.region_id, zones: region.zones }); }
    }
    regions
}

// parseConfiguredPresenceRegionSummary: `1: y1=x1-3,x5; y2=x1 (5 zones) | 2: ..`
fn regions_of_summary(text) {
    let regions = [];
    if text == "" || text == "None" { return regions; }
    for region in text.split(" | ") {
        let region_match = regex_match(`^(\d+): (.*?)(?: \(\d+ zones\))?$`, region);
        if region_match == () { continue; }
        let zones = [];
        for row in region_match[2].split("; ") {
            let row_match = regex_match(`^y(\d+)=(.+)$`, row);
            if row_match == () { continue; }
            let y = parse_int(row_match[1]);
            for range in row_match[2].split(",") {
                let range_match = regex_match(`^x(\d+)(?:-(\d+))?$`, range);
                if range_match == () { continue; }
                let start = parse_int(range_match[1]);
                let end = if range_match[2] == () { start } else { parse_int(range_match[2]) };
                for x in start..=end { zones.push(#{ x: x, y: y }); }
            }
        }
        regions.push(#{ id: parse_int(region_match[1]), zones: zones });
    }
    regions
}

// `x1-3,x5` of the sorted column numbers
fn column_ranges(columns) {
    let ranges = [];
    let start = columns[0];
    let previous = start;
    for x in columns {
        if x > previous + 1 {
            ranges.push(if start == previous { `x${start}` } else { `x${start}-${previous}` });
            start = x;
        }
        previous = x;
    }
    ranges.push(if start == previous { `x${start}` } else { `x${start}-${previous}` });
    join(ranges, ",")
}

// summarizeConfiguredPresenceRegions
fn summary(regions) {
    if regions.is_empty() { return "None"; }
    regions.sort(|a, b| a.id - b.id);
    let texts = [];
    for region in regions {
        let ys = [];
        for zone in region.zones { if !(zone.y in ys) { ys.push(zone.y); } }
        ys.sort();
        let rows = [];
        for y in ys {
            let columns = [];
            for zone in region.zones { if zone.y == y { columns.push(zone.x); } }
            columns.sort();
            rows.push(`y${y}=${column_ranges(columns)}`);
        }
        texts.push(`${region.id}: ${join(rows, "; ")} (${region.zones.len()} zones)`);
    }
    join(texts, " | ")
}

device(#{
    zigbee_model: ["lumi.motion.ac01"],
    model: "RTCZCGQ11LM",
    vendor: "Aqara",
    description: "Presence sensor FP1",
    ota: true,

    exposes: [
        e::binary("presence", access::STATE_GET, true, false).with_description("Indicates whether the device detected presence"),
        e::device_temperature(),
        e::power_outage_count(false).with_description("Number of power outages (since last pairing)"),
        e::enum_("presence_event", access::STATE, ["enter", "leave", "left_enter", "right_leave", "right_enter", "left_leave", "approach", "away"]).with_description("Presence events: \"enter\", \"leave\", \"left_enter\", \"right_leave\", \"right_enter\", \"left_leave\", \"approach\", \"away\""),
        e::enum_("monitoring_mode", access::ALL, ["undirected", "left_right"]).with_description("Monitoring mode with or without considering right and left sides"),
        e::enum_("approach_distance", access::ALL, ["far", "medium", "near"]).with_description("The distance at which the sensor detects approaching"),
        e::enum_("motion_sensitivity", access::ALL, ["low", "medium", "high"]).with_description("Different sensitivities means different static human body recognition rate and response speed of occupied"),
        e::enum_("reset_nopresence_status", access::SET, [""]).with_description("Reset the status of no presence"),
        e::enum_("action", access::STATE, ["region_*_enter", "region_*_leave", "region_*_occupied", "region_*_unoccupied"]).with_description("Most recent region event. Event template is \"region_<REGION_ID>_<EVENT_TYPE>\", where <REGION_ID> is region number (1-10), <EVENT_TYPE> is one of \"enter\", \"leave\", \"occupied\", \"unoccupied\". \"enter\" / \"leave\" events are usually triggered first, followed by \"occupied\" / \"unoccupied\" after a couple of seconds."),
        e::text("configured_regions", access::STATE).with_description("Region definitions written through Zigbee2MQTT. This is a Zigbee2MQTT-side cache and may not include regions configured by another gateway."),
        e::composite("region_upsert", "region_upsert", access::SET).with_description("Definition of a new region to be added (or replace existing one). Creating or modifying a region requires you to define which zones of a 7x4 detection grid should be active for that zone. Regions can overlap, meaning that a zone can be defined in more than one region (eg. \"zone x = 1 & y = 1\" can be added to region 1 & 2). \"Zone x = 1 & y = 1\" is the nearest zone on the right (from sensor's perspective, along the detection path).").with_feature(e::numeric("region_id", access::SET).with_value_min(1).with_value_max(10)).with_feature(e::list("zones", access::SET, e::composite("Zone position", "Zone position", access::SET).with_feature(e::numeric("x", access::SET).with_value_min(1).with_value_max(4)).with_feature(e::numeric("y", access::SET).with_value_min(1).with_value_max(7))).with_description("list of dictionaries in the format {\"x\": 1, \"y\": 1}, {\"x\": 2, \"y\": 1}")),
        e::composite("region_delete", "region_delete", access::SET).with_description("Region definition to be deleted from the device.").with_feature(e::numeric("region_id", access::SET).with_value_min(1).with_value_max(10)),
    ],

    from_zigbee: [
        lumi::fz_specific(),
        fz_region_events(),
    ],
    to_zigbee: [
        presence::tz_presence(),
        tz_lookup("monitoring_mode", 0x0144, [["undirected", 0], ["left_right", 1]]),
        tz_lookup("approach_distance", 0x0146, [["far", 0], ["medium", 1], ["near", 2]]),
        lumi::tz_motion_sensitivity(),
        #{ key: ["reset_nopresence_status"],
           convert_set: |key, value, meta| zcl::write("manuSpecificLumi", 343, "uint8", 1, #{ manufacturer_code: lumi::MANUFACTURER_CODE }) },
        tz_region_upsert(),
        tz_region_delete(),
    ],

    extend: [
        lumi::manu_specific_cluster(),
        lumi::zigbee_ota(),
    ],

    configure: [
        zcl::computed(|meta| {
            let version = meta.device.app_version;
            [zcl::set_sw_build_id(js_text(version))]
        }),
        zcl::read("manuSpecificLumi", [0x010c], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x0142], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x0144], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x0146], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
    ],
});
