use pcb_engine::*;
fn demo() -> Circuit {
    serde_json::from_str(DEMO).unwrap()
}
fn board() -> Board {
    design(&demo(), &Rules::default()).unwrap()
}
#[test]
fn standard_sources() {
    for doc in [
        easyeda::pcb(&board()),
        easyeda::schematic(&board()),
        serde_json::json!({"head":"3~1.0","extra":1,"shape":["UNKNOWN~abc"]}),
    ] {
        let output = easyeda::write(&doc).unwrap();
        assert_eq!(doc, easyeda::read(&output).unwrap());
    }
    assert!(easyeda::read("{}").is_err())
}
#[test]
fn netlist() {
    let mut bypass = demo();
    let pin = bypass.nets[1].pins.pop().unwrap();
    bypass.nets[0].pins.push(pin);
    assert!(
        bypass
            .validate()
            .unwrap_err()
            .to_string()
            .contains("BYPASS")
    );
    let mut short = demo();
    let pins = short.nets.remove(1).pins;
    short.nets[2].pins.extend(pins);
    assert!(
        short
            .validate()
            .unwrap_err()
            .to_string()
            .contains("KISA_DEVRE")
    );
    let mut c = demo();
    c.nets[0].pins[0] = "BT1.0".into();
    assert!(c.validate().is_err());
    let mut c = demo();
    c.nets[1].pins.pop();
    assert!(c.validate().is_err());
    let mut c = demo();
    c.nets[0].pins[2] = "SW1.3".into();
    c.nets[1].pins[0] = "SW1.2".into();
    assert!(c.validate().is_err());
    let mut c = demo();
    c.nets[3].pins[0] = "D1.1".into();
    c.nets[2].pins[1] = "D1.2".into();
    assert!(c.validate().is_err());
    let mut c = demo();
    c.nets[2].pins.push("BT1.1".into());
    assert!(c.validate().is_err());
    let mut c = demo();
    c.board.width_mm = Some(20.);
    assert!(place(&c, &Rules::default(), 0).is_err())
}
#[test]
fn deterministic() {
    let a = board();
    let b = board();
    assert!(a.drc().is_empty());
    assert_eq!(easyeda::pcb(&a), easyeda::pcb(&b));
    assert_eq!(
        easyeda::pcb(&a),
        easyeda::read(include_str!("../../examples/verified/pcb.json")).unwrap()
    );
    assert_eq!(
        easyeda::schematic(&a),
        easyeda::read(include_str!("../../examples/verified/schematic.json")).unwrap()
    );
    assert!(a.ground_area() > 0.90);
    assert!(a.traces.iter().all(|t| t.a.0 == t.b.0
        || t.a.1 == t.b.1
        || (t.a.0 - t.b.0).abs() == (t.a.1 - t.b.1).abs()));
    assert!(a.pads.iter().any(|p| p.pos.0 % nm(a.rules.grid) != 0));
    assert!(a.traces.len() >= 4);
}
fn has(b: &Board, code: &str) {
    assert!(
        b.drc().iter().any(|e| e.starts_with(code)),
        "{} {:?}",
        code,
        b.drc()
    )
}
#[test]
fn drc_failures() {
    let b = board();
    let mut a = b.clone();
    a.traces.clear();
    has(&a, "D08");
    assert!(a.score().is_err());
    let mut a = b.clone();
    a.traces[0].width = 1;
    has(&a, "D05");
    let mut a = b.clone();
    a.traces[0].a = Pt(0, 0);
    has(&a, "D07");
    let mut a = b.clone();
    a.pads[0].drill = nm(0.1);
    has(&a, "D06");
    let mut a = b.clone();
    a.centers[0] = a.centers[1];
    has(&a, "D10");
    let mut a = b.clone();
    a.pads[0].pos = a.pads[1].pos;
    has(&a, "D09");
    let mut a = b.clone();
    a.pads[0].pos = a.pads[1].pos.offset(nm(2.1), 0);
    has(&a, "D03");
    let mut a = b.clone();
    a.vias.push(Via {
        pos: a.pads[0].pos,
        net: a.pads[0].net,
    });
    has(&a, "D04");
    let mut a = b.clone();
    let p = a.pads[0].pos.offset(0, nm(1.35));
    a.traces.push(Trace {
        a: p,
        b: p.offset(MM, 0),
        width: nm(0.5),
        net: 3,
        layer: 1,
    });
    has(&a, "D02");
    let mut a = b.clone();
    for n in 0..2 {
        let p = Pt(3 * MM, 2 * MM + n * nm(0.6));
        a.traces.push(Trace {
            a: p,
            b: p.offset(MM, 0),
            width: nm(0.5),
            net: n as usize,
            layer: 1,
        })
    }
    has(&a, "D01");
}
#[test]
fn layers_and_clearance() {
    let mut b = board();
    b.pads[0].drill = 0;
    let p = b.pads[0].pos;
    b.traces.push(Trace {
        a: p,
        b: p.offset(MM, 0),
        net: 2,
        layer: 2,
        width: nm(0.25),
    });
    assert!(!b.drc().iter().any(|e| e.starts_with("D09")));
    b.traces.last_mut().unwrap().layer = 1;
    has(&b, "D09")
}
#[test]
fn matching_component_ids() {
    let b = board();
    let sch = easyeda::schematic(&b);
    let pcb = easyeda::pcb(&b);
    let ids = |v: &serde_json::Value| {
        v["shape"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|s| {
                s.as_str()
                    .filter(|p| p.starts_with("LIB~"))
                    .map(|p| p.split('~').nth(6).unwrap().to_string())
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&sch).len(), 4);
    assert_eq!(ids(&sch), ids(&pcb));
    assert_eq!(easyeda::stats(&pcb)["objects"]["PAD"], 10)
}
