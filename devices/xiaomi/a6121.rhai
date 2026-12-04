// Xiaomi A6121 — Vima Smart Lock
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.lock.v1"), with
// lumi_lock_report ported below.

// herdsman reads `0x${value.toString(16)}` and takes byte pairs as *decimal* numbers
// (`Number("12")`), so only all-digit pairs match.
fn decimal(s) {
    if s.len() == 0 { return 0; }
    for c in s.chars() { if !"0123456789".contains(c) { return (); } }
    parse_int(s)
}

device(#{
    zigbee_model: ["lumi.lock.v1"],
    model: "A6121",
    vendor: "Xiaomi",
    description: "Vima Smart Lock",

    from_zigbee: [
        #{ cluster: "genBasic", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let raw = msg.data["65328"];
               if raw == () || raw == 0 || raw == "" { return (); }
               let hex = if type_of(raw) == "i64" { raw.to_hex() } else { raw.to_string() };
               let state = decimal(hex.sub_string(0, 2));
               let action = decimal(hex.sub_string(2, 2));
               let keynum = decimal(hex.sub_string(4, 2));
               if state == 11 {
                   if action == 1 { return #{ keyerror: true, inserted: "unknown" }; }
                   if action == 3 { return #{ keyerror: true, inserted: keynum }; }
                   if action == 7 { return #{ keyerror: true, inserted: "strange" }; }
               }
               if state == 12 {
                   if action == 1 { return #{ inserted: keynum }; }
                   if action == 11 { return #{ forgotten: keynum }; }
               }
           } },
    ],
    to_zigbee: [],
    exposes: [e::text("inserted", access::STATE)],
});
