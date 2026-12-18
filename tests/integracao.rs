
#[test] fn demo_best_comfort(){let a=ara1843::demo_analysis();assert!(a.headline.contains("Aurora Express"));assert!(a.headline.contains("75.43"));}
#[test] fn arrival_wraps_midnight(){assert_eq!(ara1843::clock(21.5+9.5),"07:00");assert_eq!(ara1843::clock(23.0+7.5),"06:30");}
#[test] fn comfort_and_sleep(){let j=ara1843::json::parse(r#"{"routes":[{"name":"X","depart_h":22,"duration_h":10,"stops":2,"pitch_cm":110,"recline_deg":160,"price":100}]}"#).unwrap();
 let a=ara1843::analyze(&j).unwrap();assert_eq!(a.items[0].value,96.0);assert!(a.items[0].detail.contains("sleep ~7.0h"));}
#[test] fn rejects_bad_input(){assert!(ara1843::analyze(&ara1843::json::parse(r#"{"routes":[]}"#).unwrap()).is_err());
 assert!(ara1843::analyze(&ara1843::json::parse(r#"{"routes":[{"name":"X","depart_h":25,"duration_h":5,"stops":0,"pitch_cm":90,"recline_deg":120,"price":1}]}"#).unwrap()).is_err());}
#[test] fn json_parser_nested(){let j=ara1843::json::parse(r#"{"a":[1,2.5,"xé",true,null]}"#).unwrap();assert_eq!(j.get("a").unwrap().arr().unwrap().len(),5);}
#[test] fn chart_deterministic(){let a=ara1843::demo_analysis();assert_eq!(ara1843::chart_svg(&a),ara1843::chart_svg(&a));}

#[test] fn trilingual_page_and_readmes(){
 let p=ara1843::pagina::PAGE;
 for l in ["\"en\":","\"pt\":","\"es\":"]{assert!(p.contains(l),"missing {l}");}
 for k in ["title","sub","hero","note","demo","analyze","input","result","summary","footer"]{
   assert!(p.matches(&format!("\"{k}\":")).count()>=3,"key {k} not in 3 languages");}
 assert!(p.contains("localStorage")&&p.contains("data-lang"));
 let root=env!("CARGO_MANIFEST_DIR");
 for f in ["README.md","README.pt-BR.md","README.es.md"]{
   let s=std::fs::read_to_string(format!("{root}/{f}")).unwrap();
   assert!(s.contains("README.pt-BR.md")&&s.contains("README.es.md")&&s.contains("demo.gif"),"{f} links");}
}
#[test] fn result_json_shape(){let s=ara1843::result_json(&ara1843::demo_analysis());assert!(s.contains("\"agent\":\"ara1843\""));assert!(ara1843::json::parse(&s).is_ok());}
