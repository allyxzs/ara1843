
#[derive(Debug,Clone,PartialEq)]
pub enum Json{Null,Bool(bool),Num(f64),Str(String),Arr(Vec<Json>),Obj(Vec<(String,Json)>)}
impl Json{
 pub fn get(&self,k:&str)->Option<&Json>{if let Json::Obj(m)=self{m.iter().find(|(a,_)|a==k).map(|(_,v)|v)}else{None}}
 pub fn arr(&self)->Option<&Vec<Json>>{if let Json::Arr(a)=self{Some(a)}else{None}}
 pub fn num(&self)->Option<f64>{if let Json::Num(n)=self{Some(*n)}else{None}}
 pub fn s(&self)->Option<&str>{if let Json::Str(s)=self{Some(s)}else{None}}
 pub fn req_num(&self,k:&str)->Result<f64,String>{self.get(k).and_then(|v|v.num()).ok_or_else(||format!("missing number field: {k}"))}
 pub fn req_str(&self,k:&str)->Result<String,String>{self.get(k).and_then(|v|v.s()).map(|s|s.to_string()).ok_or_else(||format!("missing string field: {k}"))}
}
pub fn parse(src:&str)->Result<Json,String>{let b:Vec<char>=src.chars().collect();let mut i=0usize;let v=value(&b,&mut i)?;ws(&b,&mut i);if i!=b.len(){return Err("trailing characters".into())}Ok(v)}
fn ws(b:&[char],i:&mut usize){while *i<b.len()&&b[*i].is_whitespace(){*i+=1}}
fn value(b:&[char],i:&mut usize)->Result<Json,String>{ws(b,i);if *i>=b.len(){return Err("unexpected end".into())}
 match b[*i]{'{'=>{*i+=1;let mut m=Vec::new();ws(b,i);if *i<b.len()&&b[*i]=='}'{*i+=1;return Ok(Json::Obj(m))}
   loop{ws(b,i);let k=match value(b,i)?{Json::Str(s)=>s,_=>return Err("object key must be string".into())};ws(b,i);
   if *i>=b.len()||b[*i]!=':'{return Err("expected :".into())}*i+=1;let v=value(b,i)?;m.push((k,v));ws(b,i);
   if *i<b.len()&&b[*i]==','{*i+=1;continue}if *i<b.len()&&b[*i]=='}'{*i+=1;break}return Err("expected , or }".into())}Ok(Json::Obj(m))}
 '['=>{*i+=1;let mut a=Vec::new();ws(b,i);if *i<b.len()&&b[*i]==']'{*i+=1;return Ok(Json::Arr(a))}
   loop{a.push(value(b,i)?);ws(b,i);if *i<b.len()&&b[*i]==','{*i+=1;continue}if *i<b.len()&&b[*i]==']'{*i+=1;break}return Err("expected , or ]".into())}Ok(Json::Arr(a))}
 '"'=>{*i+=1;let mut s=String::new();while *i<b.len(){let c=b[*i];*i+=1;match c{'"'=>return Ok(Json::Str(s)),
   '\\'=>{if *i>=b.len(){break}let e=b[*i];*i+=1;match e{'n'=>s.push('\n'),'t'=>s.push('\t'),'r'=>s.push('\r'),'"'=>s.push('"'),'\\'=>s.push('\\'),'/' =>s.push('/'),
   'u'=>{let h:String=b[*i..(*i+4).min(b.len())].iter().collect();*i+=4;s.push(char::from_u32(u32::from_str_radix(&h,16).unwrap_or(0xfffd)).unwrap_or('\u{fffd}'))}_=>s.push(e)}}
   _=>s.push(c)}}Err("unterminated string".into())}
 't'=>{lit(b,i,"true")?;Ok(Json::Bool(true))}'f'=>{lit(b,i,"false")?;Ok(Json::Bool(false))}'n'=>{lit(b,i,"null")?;Ok(Json::Null)}
 _=>{let st=*i;while *i<b.len()&&"-+0123456789.eE".contains(b[*i]){*i+=1}let t:String=b[st..*i].iter().collect();t.parse::<f64>().map(Json::Num).map_err(|_|"bad number".to_string())}}}
fn lit(b:&[char],i:&mut usize,w:&str)->Result<(),String>{for c in w.chars(){if *i>=b.len()||b[*i]!=c{return Err("bad literal".into())}*i+=1}Ok(())}
pub fn esc(s:&str)->String{let mut o=String::new();for c in s.chars(){match c{'"'=>o.push_str("\\\""),'\\'=>o.push_str("\\\\"),'\n'=>o.push_str("\\n"),c if (c as u32)<0x20=>o.push_str(&format!("\\u{:04x}",c as u32)),c=>o.push(c)}}o}
