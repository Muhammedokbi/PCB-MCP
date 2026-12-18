use anyhow::{Context, Result, ensure};
use pcb_engine::*;
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ServerCapabilities, ServerConfig},
    schemars::{self, JsonSchema},
    tool, tool_handler, tool_router,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};
#[derive(Deserialize, JsonSchema)]
struct New {
    genislik_mm: Option<f64>,
    yukseklik_mm: Option<f64>,
    katman: Option<u8>,
}
#[derive(Deserialize, JsonSchema)]
struct Search {
    sorgu: String,
}
#[derive(Deserialize, JsonSchema)]
struct SessionId {
    oturum_id: u64,
}
#[derive(Deserialize, JsonSchema)]
struct Add {
    oturum_id: u64,
    #[serde(rename = "ref")]
    reference: String,
    parca: String,
    deger: String,
    blok: String,
}
#[derive(Deserialize, JsonSchema)]
struct Connect {
    oturum_id: u64,
    net: String,
    sinif: String,
    pinler: Vec<String>,
}
#[derive(Deserialize, JsonSchema)]
struct Design {
    /// Örnek devre için pil-buton-led seçin. Özel devrelerde components ve nets içeren devre nesnesini gönderin.
    ornek: Option<String>,
    devre: Option<Input>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Input {
    width_mm: Option<f64>,
    height_mm: Option<f64>,
    components: Vec<Item>,
    nets: Vec<Link>,
}
#[derive(Deserialize, JsonSchema)]
struct Item {
    #[serde(rename = "ref")]
    reference: String,
    part: String,
    value: String,
    block: String,
}
#[derive(Deserialize, JsonSchema)]
struct Link {
    name: String,
    class: String,
    pins: Vec<String>,
}
struct Session {
    c: Circuit,
    b: Option<Board>,
}
#[derive(Clone)]
struct Server {
    #[expect(dead_code, reason = "rmcp tool_handler")]
    tool_router: ToolRouter<Self>,
    sessions: Arc<Mutex<BTreeMap<u64, Session>>>,
    out: PathBuf,
    rules: Rules,
}
fn reply(r: Result<Value>) -> CallToolResult {
    match r {
        Ok(v) => CallToolResult::structured(json!({"ok":true,"sonuc":v})),
        Err(e) => {
            let msg = format!("{e:#}");
            CallToolResult::structured_error(
                json!({"ok":false,"hata":msg.split(':').next(),"mesaj":msg,"oneri":"Girdiyi ve oturum durumunu kontrol edin. Parça pinlerini kutuphane_ara ile doğrulayın."}),
            )
        }
    }
}
impl Session {
    fn board(&self) -> Result<&Board> {
        self.b.as_ref().context("YERLESIM_YOK: yerleştirme gerekli")
    }
}
impl Server {
    fn with(&self, id: u64, f: impl FnOnce(&mut Session) -> Result<Value>) -> CallToolResult {
        reply((|| {
            let mut sessions = self.sessions.lock().map_err(|_| anyhow::anyhow!("KILIT"))?;
            f(sessions
                .get_mut(&id)
                .context("OTURUM_YOK: kart_olustur çağırın")?)
        })())
    }
    fn new_session(&self, c: Circuit, b: Option<Board>) -> Result<u64> {
        let mut sessions = self.sessions.lock().map_err(|_| anyhow::anyhow!("KILIT"))?;
        let id = sessions.keys().next_back().copied().unwrap_or(0) + 1;
        sessions.insert(id, Session { c, b });
        Ok(id)
    }
    fn save(&self, b: &Board, id: u64) -> Result<Value> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let path = self.out.join(format!("kart-{id}-{stamp}"));
        std::fs::create_dir_all(&self.out)?;
        std::fs::create_dir(&path)?;
        render::export(b, &path)
    }
}
#[tool_router]
impl Server {
    #[tool(description = "Boş iki katmanlı kart aç. Ölçüler mm, belirtilmezse otomatik.")]
    fn kart_olustur(&self, Parameters(a): Parameters<New>) -> CallToolResult {
        reply((|| {
            let board = Size {
                layers: a.katman.unwrap_or(2),
                width_mm: a.genislik_mm,
                height_mm: a.yukseklik_mm,
            };
            ensure!(
                board.layers == 2
                    && [board.width_mm, board.height_mm]
                        .into_iter()
                        .flatten()
                        .all(|v| (5.0..=120.).contains(&v)),
                "BOYUT: 5–120 mm, iki katman"
            );
            Ok(
                json!({"oturum_id":self.new_session(Circuit{board,components:vec![],nets:vec![]},None)?}),
            )
        })())
    }
    #[tool(
        description = "Yerel parça kataloğu. Boş sorgu tümünü getirir. Pad ölçüleri ve ofsetler mm."
    )]
    fn kutuphane_ara(&self, Parameters(a): Parameters<Search>) -> CallToolResult {
        let q = a.sorgu.to_lowercase();
        reply(Ok(json!(
            LIB.iter()
                .filter(|p| format!(
                    "{} {} {} {} {} {}",
                    p.id, p.value, p.mpn, p.pkg, p.lcsc, p.keywords
                )
                .to_lowercase()
                .contains(&q))
                .collect::<Vec<_>>()
        )))
    }
    #[tool(
        description = "Katalogdaki parça ve değerle bileşen ekle. Blok örnekleri power, input, output."
    )]
    fn parca_ekle(&self, Parameters(a): Parameters<Add>) -> CallToolResult {
        self.with(a.oturum_id, |s| {
            s.c.add(Component {
                reference: a.reference,
                part: a.parca,
                value: a.deger,
                block: a.blok,
            })?;
            s.b = None;
            Ok(json!(s.c.components))
        })
    }
    #[tool(
        description = "REF.PAD uçlarını bağla. Sınıf power, signal veya ground. Buton 1-2 ve 3-4 çiftleri kendi içinde aynı nette olmalı."
    )]
    fn net_bagla(&self, Parameters(a): Parameters<Connect>) -> CallToolResult {
        self.with(a.oturum_id, |s| {
            s.c.connect(Net {
                name: a.net,
                class: a.sinif,
                pins: a.pinler,
            })?;
            s.b = None;
            Ok(json!(s.c.nets))
        })
    }
    #[tool(description = "Pinleri, bağlantıları ve polariteyi kontrol et.")]
    fn netlist_dogrula(&self, Parameters(a): Parameters<SessionId>) -> CallToolResult {
        self.with(a.oturum_id, |s| Ok(json!(s.c.validate()?)))
    }
    #[tool(description = "Bileşenleri otomatik yerleştir. Dönüş birimi nanometredir.")]
    fn yerlestir(&self, Parameters(a): Parameters<SessionId>) -> CallToolResult {
        self.with(a.oturum_id, |s| {
            s.b = Some(place(&s.c, &self.rules, 0)?);
            Ok(json!({"centers_nm":s.board()?.centers,"size_nm":s.board()?.size}))
        })
    }
    #[tool(description = "Mevcut yerleşimde A* ile iki katmanlı yol çiz.")]
    fn yol_ciz(&self, Parameters(a): Parameters<SessionId>) -> CallToolResult {
        self.with(a.oturum_id, |s| {
            s.b = Some(route(s.board()?)?);
            Ok(json!(s.board()?.score()?))
        })
    }
    #[tool(description = "Motor DRC hatalarını döndür. EasyEDA kontrolü ayrıca yapılır.")]
    fn drc_calistir(&self, Parameters(a): Parameters<SessionId>) -> CallToolResult {
        self.with(a.oturum_id, |s| Ok(json!({"hatalar":s.board()?.drc()})))
    }
    #[tool(description = "Sadelik puanını ve ölçümleri döndür. Düşük daha iyi.")]
    fn puan_al(&self, Parameters(a): Parameters<SessionId>) -> CallToolResult {
        self.with(a.oturum_id, |s| Ok(json!(s.board()?.score()?)))
    }
    #[tool(description = "Şema ve PCB için SVG önizlemelerini döndür.")]
    fn onizleme(&self, Parameters(a): Parameters<SessionId>) -> CallToolResult {
        self.with(a.oturum_id,|s|Ok(json!({"pcb":render::pcb_svg(s.board()?),"schematic":render::schematic_svg(s.board()?)})))
    }
    #[tool(
        description = "Motor DRC temizse yeni bir dizine EasyEDA Standard, SVG, BOM ve rapor yaz."
    )]
    fn disa_aktar(&self, Parameters(a): Parameters<SessionId>) -> CallToolResult {
        self.with(a.oturum_id, |s| self.save(s.board()?, a.oturum_id))
    }
    #[tool(
        description = "Doğal dil isteğini katalog parçaları ve netlere çevirip devre olarak ver. CR2032, butona basınca yanan kırmızı LED ve 560R örneği için sadece ornek='pil-buton-led' gönder. En iyi temiz adayı seçip yerel dosyalara aktarır."
    )]
    fn devre_tasarla(&self, Parameters(a): Parameters<Design>) -> CallToolResult {
        reply((|| {
            let c = match (a.ornek.as_deref(), a.devre) {
                (Some("pil-buton-led"), None) => serde_json::from_str(DEMO)?,
                (None, Some(d)) => Circuit {
                    board: Size {
                        width_mm: d.width_mm,
                        height_mm: d.height_mm,
                        layers: 2,
                    },
                    components: d
                        .components
                        .into_iter()
                        .map(|p| Component {
                            reference: p.reference,
                            part: p.part,
                            value: p.value,
                            block: p.block,
                        })
                        .collect(),
                    nets: d
                        .nets
                        .into_iter()
                        .map(|n| Net {
                            name: n.name,
                            class: n.class,
                            pins: n.pins,
                        })
                        .collect(),
                },
                _ => anyhow::bail!("GIRDI: ornek veya devre gerekli"),
            };
            let b = design(&c, &self.rules)?;
            let id = self.new_session(c, Some(b.clone()))?;
            let mut v = self.save(&b, id)?;
            v["oturum_id"] = id.into();
            Ok(v)
        })())
    }
}
#[tool_handler]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }
}
#[tokio::main]
async fn main() -> Result<()> {
    let out = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("output"));
    let rules = if let Some(p) = std::env::args_os().nth(2) {
        toml::from_str(&std::fs::read_to_string(p)?)?
    } else {
        Rules::default()
    };
    rules.validate()?;
    let server = Server {
        tool_router: Server::tool_router(),
        sessions: Default::default(),
        out,
        rules,
    };
    server
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
