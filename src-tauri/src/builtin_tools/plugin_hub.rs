use crate::time_util::now_datetime_str;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MicroPlugin {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub category: String,
    pub version: String,
    pub author: String,
    pub description: String,
    /// Self-contained offline HTML/CSS/JS rendered inside a strict zero-network sandbox iframe
    pub html: String,
    #[serde(default)]
    pub file_path: String,
}

fn plugins_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("plugins")
}

fn ensure_seed_plugins(dir: &Path) {
    let _ = fs::create_dir_all(dir);
    let has_any = fs::read_dir(dir)
        .ok()
        .map(|it| {
            it.flatten()
                .any(|e| e.path().extension().is_some_and(|x| x == "json"))
        })
        .unwrap_or(false);
    if has_any {
        return;
    }

    let tax_plugin = MicroPlugin {
        id: "demo-tax-calc".into(),
        name: "增值税含税/不含税速算器".into(),
        icon: "🧮".into(),
        category: "财务办公".into(),
        version: "1.0.0".into(),
        author: "ToolShelf 官方示例".into(),
        description: "开票与报销刚需：输入含税或不含税金额，一键算出税额与人民币大写".into(),
        file_path: String::new(),
        html: r#"<!doctype html><html><head><meta charset="utf-8"><style>
body{font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;margin:0;padding:16px;background:#f5f5f7;color:#1d1d1f}
.card{background:#fff;border-radius:12px;padding:16px;box-shadow:0 2px 10px rgba(0,0,0,.06)}
label{display:block;font-size:12px;color:#6e6e73;margin:10px 0 4px}
input,select{width:100%;box-sizing:border-box;padding:8px 10px;border:1px solid #d2d2d7;border-radius:8px;font-size:14px}
.grid{display:grid;grid-template-columns:1fr 1fr 1fr;gap:10px;margin-top:14px}
.box{background:#f5f5f7;border-radius:10px;padding:10px;text-align:center}
.val{font-size:18px;font-weight:700;color:#007aff;margin-top:4px}
.cap{margin-top:12px;padding:10px;background:#eef5ff;border-radius:8px;font-size:13px;color:#0051b5}
</style></head><body><div class="card">
<label>输入金额（元）</label><input id="amt" type="number" value="10000" step="0.01"/>
<label>计算方向</label><select id="mode"><option value="incl">已知含税价 → 反推不含税价与税额</option><option value="excl">已知不含税价 → 计算含税价与税额</option></select>
<label>税率</label><select id="rate"><option value="0.01">1%（小规模）</option><option value="0.03">3%（小规模）</option><option value="0.06" selected>6%（现代服务）</option><option value="0.09">9%（建筑/运输）</option><option value="0.13">13%（一般货物）</option></select>
<div class="grid">
  <div class="box"><div>不含税金额</div><div class="val" id="vExcl">-</div></div>
  <div class="box"><div>税额</div><div class="val" id="vTax">-</div></div>
  <div class="box"><div>价税合计</div><div class="val" id="vIncl">-</div></div>
</div>
<div class="cap" id="vCap"></div>
</div><script>
function toCN(n){if(isNaN(n))return"";const d="零壹贰叁肆伍陆柒捌玖",u=["","拾","佰","仟"],g=["","万","亿"];let s=Math.round(Math.abs(n)*100);if(!s)return"零元整";let f=s%100,int=Math.floor(s/100),res="",gi=0;while(int>0){let part=int%10000,ps="",zero=false;for(let i=0;i<4;i++){let x=part%10;part=Math.floor(part/10);if(x===0){if(ps&&!zero)ps="零"+ps;zero=true}else{ps=d[x]+u[i]+ps;zero=false}}if(ps)res=ps+g[gi]+res;int=Math.floor(int/10000);gi++}res+="元";if(!f)return res+"整";let j=Math.floor(f/10),fe=f%10;if(j)res+=d[j]+"角";else res+="零";if(fe)res+=d[fe]+"分";return res}
function calc(){const a=parseFloat(amt.value)||0,r=parseFloat(rate.value)||0;let ex,tx,inc;if(mode.value==="incl"){inc=a;ex=a/(1+r);tx=inc-ex}else{ex=a;tx=a*r;inc=ex+tx}vExcl.textContent=ex.toFixed(2);vTax.textContent=tx.toFixed(2);vIncl.textContent=inc.toFixed(2);vCap.textContent="价税合计大写："+toCN(inc)}
[amt,mode,rate].forEach(el=>el.addEventListener("input",calc));calc();
</script></body></html>"#.into(),
    };

    let cron_plugin = MicroPlugin {
        id: "demo-cron-helper".into(),
        name: "Cron 定时表达式速查器".into(),
        icon: "⏱️".into(),
        category: "开发效率".into(),
        version: "1.0.0".into(),
        author: "ToolShelf 官方示例".into(),
        description: "离线解析 5 段 Cron 表达式，并提供高频定时模板一键套用".into(),
        file_path: String::new(),
        html: r#"<!doctype html><html><head><meta charset="utf-8"><style>
body{font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;margin:0;padding:16px;background:#f5f5f7;color:#1d1d1f}
.card{background:#fff;border-radius:12px;padding:16px;box-shadow:0 2px 10px rgba(0,0,0,.06)}
input{width:100%;box-sizing:border-box;padding:10px 12px;border:1px solid #d2d2d7;border-radius:10px;font-family:monospace;font-size:16px}
.out{margin-top:12px;padding:12px;border-radius:10px;background:#eef5ff;color:#004ea8;font-size:14px;font-weight:600}
.chips{display:flex;flex-wrap:wrap;gap:6px;margin-top:12px}
button{border:1px solid #d2d2d7;background:#fff;border-radius:999px;padding:5px 11px;cursor:pointer;font-size:12px}
button:hover{border-color:#007aff;color:#007aff}
</style></head><body><div class="card">
<input id="expr" value="0 9 * * 1-5" placeholder="分 时 日 月 周"/>
<div class="out" id="desc"></div>
<div class="chips">
<button data-v="*/5 * * * *">每 5 分钟</button>
<button data-v="0 * * * *">每小时整点</button>
<button data-v="0 9 * * 1-5">工作日早 9 点</button>
<button data-v="30 23 * * *">每天 23:30</button>
<button data-v="0 0 1 * *">每月 1 号零点</button>
</div></div><script>
function parse(v){const p=v.trim().split(/\s+/);if(p.length!==5)return"请输入标准 5 段 Cron（分 时 日 月 周）";const[m,h,d,mo,w]=p;return`分钟[${m}] · 小时[${h}] · 日期[${d}] · 月份[${mo}] · 星期[${w}]`}
function update(){desc.textContent=parse(expr.value)}
expr.addEventListener("input",update);document.querySelectorAll("button").forEach(b=>b.onclick=()=>{expr.value=b.dataset.v;update()});update();
</script></body></html>"#.into(),
    };

    for p in [tax_plugin, cron_plugin] {
        let path = dir.join(format!("{}.json", p.id));
        if let Ok(json) = serde_json::to_string_pretty(&p) {
            let _ = fs::write(path, json);
        }
    }
}

pub fn list_plugins(data_dir: &Path) -> Vec<MicroPlugin> {
    let dir = plugins_dir(data_dir);
    ensure_seed_plugins(&dir);
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|e| e == "json") {
                if let Ok(raw) = fs::read_to_string(&p) {
                    if let Ok(mut plug) = serde_json::from_str::<MicroPlugin>(&raw) {
                        plug.file_path = p.to_string_lossy().to_string();
                        out.push(plug);
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn save_plugin(data_dir: &Path, mut plugin: MicroPlugin) -> Result<Vec<MicroPlugin>, String> {
    if plugin.name.trim().is_empty() || plugin.html.trim().is_empty() {
        return Err("请填写插件名称与离线 HTML 内容".to_string());
    }
    let dir = plugins_dir(data_dir);
    let _ = fs::create_dir_all(&dir);
    if plugin.id.trim().is_empty() {
        plugin.id = format!("plug-{}", now_datetime_str().replace([' ', ':', '-'], ""));
    }
    let safe_id: String = plugin
        .id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let target = dir.join(format!("{}.json", safe_id));
    plugin.file_path = target.to_string_lossy().to_string();
    let json = serde_json::to_string_pretty(&plugin).map_err(|e| e.to_string())?;
    fs::write(&target, json).map_err(|e| e.to_string())?;
    Ok(list_plugins(data_dir))
}

pub fn import_plugin_file(data_dir: &Path, source_path: &str) -> Result<Vec<MicroPlugin>, String> {
    let raw = fs::read_to_string(source_path).map_err(|e| format!("读取插件文件失败: {}", e))?;
    let plugin: MicroPlugin =
        serde_json::from_str(&raw).map_err(|_| "不是有效的 ToolShelf 微插件 JSON 文件".to_string())?;
    save_plugin(data_dir, plugin)
}

pub fn delete_plugin(data_dir: &Path, id: &str) -> Result<Vec<MicroPlugin>, String> {
    let list = list_plugins(data_dir);
    if let Some(p) = list.into_iter().find(|x| x.id == id) {
        if !p.file_path.is_empty() && Path::new(&p.file_path).exists() {
            // Safe delete to Recycle Bin (zero permanent deletion!)
            trash::delete(&p.file_path).map_err(|e| format!("移入回收站失败: {}", e))?;
        }
    }
    Ok(list_plugins(data_dir))
}
