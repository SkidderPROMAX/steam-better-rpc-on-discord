use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use serde_json::{json, Value};
const ID: &str = "1584899363954499676";
#[derive(Default)]
pub struct Rpc {
    client: Option<DiscordIpcClient>,
    seq: u64,
}
impl Rpc {
    pub fn publish(&mut self, activity: Value) -> Result<(), Box<dyn std::error::Error>> {
        if self.client.is_none() {
            let mut client = DiscordIpcClient::new(ID)?;
            client.connect_ipc()?;
            client.send(json!({"v":1,"client_id":ID}), 0)?;
            if client.recv()?.1["evt"] != "READY" {
                return Err("Discord rejected the application".into());
            }
            self.client = Some(client);
        }
        let c = self.client.as_mut().unwrap();
        self.seq += 1;
        let nonce = self.seq.to_string();
        c.send(json!({"cmd":"SET_ACTIVITY","args":{"pid":std::process::id(),"activity":activity},"nonce":nonce}),1)?;
        loop {
            let (op, v) = c.recv()?;
            match op {
                2 => return Err("Discord closed the connection".into()),
                3 => c.send(v, 4)?,
                1 if v["nonce"] == nonce => {
                    if v["evt"] == "ERROR" {
                        return Err("Discord rejected the activity".into());
                    }
                    return Ok(());
                }
                _ => (),
            }
        }
    }
}
pub fn payload(
    id: u32,
    name: &str,
    fields: &[String],
    start: u64,
    timer: bool,
    art: bool,
) -> Value {
    if id == 0 {
        return Value::Null;
    }
    let mut v = json!({"type":0,"details":name.chars().take(128).collect::<String>()});
    if !fields.is_empty() {
        v["state"] = json!(fields.join(" · ").chars().take(128).collect::<String>())
    }
    if timer {
        v["timestamps"] = json!({"start":start})
    }
    if art {
        v["assets"] = json!({"large_image":format!("https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{id}/header.jpg")})
    }
    v
}
#[test]
fn basic() {
    assert_eq!(
        payload(4000, "Garry's Mod", &[], 0, false, false),
        json!({"type":0,"details":"Garry's Mod"})
    );
    assert!(payload(0, "", &[], 0, true, true).is_null());
}
