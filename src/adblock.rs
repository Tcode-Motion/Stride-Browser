//! Layered ad, tracker, and malware blocking engine for Stride Browser,
//! powered by Brave's open-source `adblock-rust` (`adblock` crate, MPL-2.0).
//!
//! Architecture:
//! 1. **Single shared `adblock::Engine`** across all tabs (never one engine per tab).
//! 2. **Network layer**: full ABP / EasyList / EasyPrivacy / uBlock syntax matching
//!    via `adblock::request::Request` (URL, initiator/source URL, resource type,
//!    third-party check, exception rules `@@`).
//! 3. **Cosmetic layer**: `engine.url_cosmetic_resources(page_url)` + restrained
//!    CSS-only hiding injected via `adoptedStyleSheets` (no fragile `setInterval`
//!    YouTube skip-button loops).
//! 4. **Binary cache**: `serialize()` / `deserialize()` to `filters.dat` so startup
//!    avoids re-parsing rule lists.
//!
//! Honest WebView2 limitation: WebView2 does not expose Chromium's
//! `declarativeNetRequest` or full `webRequestBlocking` APIs. Network filtering
//! executes inside `AddWebResourceRequestedFilter` + `WebResourceRequested`
//! with zero disk or network I/O inside the request callback.

use crate::store::{self, host_of};
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockCategory {
    Ad,
    Tracker,
    Malware,
}

/// Persistent user configuration for Stride Shield (stored in `adblock.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ShieldConfig {
    pub paused_sites: Vec<String>,
    pub custom_block: Vec<String>,
    pub custom_allow: Vec<String>,
    pub block_trackers: bool,
    pub block_malware: bool,
    pub cosmetic_enabled: bool,
    pub total_ads: u64,
    pub total_trackers: u64,
    pub total_malware: u64,
}

impl ShieldConfig {
    pub fn with_defaults() -> Self {
        Self {
            block_trackers: true,
            block_malware: true,
            cosmetic_enabled: true,
            ..Default::default()
        }
    }

    pub fn load(dir: &Path) -> Self {
        store::load::<Self>(dir, "adblock.json").unwrap_or_else(Self::with_defaults)
    }

    pub fn save(&self, dir: &Path) -> bool {
        store::save(dir, "adblock.json", self)
    }

    pub fn is_site_paused(&self, page_url: &str) -> bool {
        store::on_site(&self.paused_sites, page_url)
    }

    pub fn toggle_site(&mut self, page_url: &str) -> bool {
        let Some(site) = store::site_of(page_url) else {
            return false;
        };
        if let Some(pos) = self.paused_sites.iter().position(|s| s == &site) {
            self.paused_sites.remove(pos);
            false
        } else {
            self.paused_sites.push(site);
            self.paused_sites.sort();
            self.paused_sites.dedup();
            true
        }
    }
}

/// Reputable maintained filter-list subscription endpoints (used only on explicit user update).
pub const FILTER_SUBSCRIPTIONS: [(&str, &str); 4] = [
    ("EasyList", "https://easylist.to/easylist/easylist.txt"),
    ("EasyPrivacy", "https://easylist.to/easylist/easyprivacy.txt"),
    ("uBlock Filters", "https://raw.githubusercontent.com/uBlockOrigin/uAssets/master/filters/filters.txt"),
    ("EasyList India", "https://easylist-downloads.adblockplus.org/indianlist.txt"),
];

pub const AD_DOMAINS: &[&str] = &[
    "doubleclick.net", "googlesyndication.com", "googleadservices.com", "adservice.google.com",
    "amazon-adsystem.com", "adnxs.com", "adsrvr.org", "criteo.com", "criteo.net",
    "taboola.com", "outbrain.com", "rubiconproject.com", "pubmatic.com", "openx.net",
    "casalemedia.com", "moatads.com", "adform.net", "smartadserver.com", "bidswitch.net",
    "yieldmo.com", "sharethrough.com", "3lift.com", "teads.tv", "mgid.com", "mgid.net",
    "revcontent.com", "revcontent.net", "propellerads.com", "popads.net", "popcash.net",
    "adsterra.com", "exoclick.com", "adcolony.com", "serving-sys.com", "media.net",
    "zedo.com", "adroll.com", "innity.com", "innity.net", "googletagservices.com",
    "ads-twitter.com", "static.ads-twitter.com", "ads.tiktok.com", "ads.yahoo.com",
    "advertising.com", "2mdn.net", "indexww.com", "contextweb.com", "lijit.com",
    "sonobi.com", "spotxchange.com", "spotx.tv", "adsafeprotected.com", "adsymptotic.com",
    "everesttech.net", "gumgum.com", "districtm.io", "yieldlab.net", "improvedigital.com",
    "onetag.com", "richaudience.com", "adyoulike.com", "connatix.com", "vidazoo.com",
    "aniview.com", "primis.tech", "smaato.net", "inmobi.com", "applovin.com",
    "vungle.com", "chartboost.com", "mopub.com", "pubnative.net", "adkernel.com",
    "smartclip.net", "adtelligent.com", "juicyads.com", "trafficjunky.com", "hilltopads.net",
    "clickadu.com", "a-mo.net", "admaven.com",
];

pub const TRACKER_DOMAINS: &[&str] = &[
    "google-analytics.com", "googletagmanager.com", "scorecardresearch.com", "quantserve.com",
    "quantcast.com", "hotjar.com", "mouseflow.com", "fullstory.com", "crazyegg.com",
    "chartbeat.com", "demdex.net", "bluekai.com", "app-measurement.com", "branch.io",
    "amplitude.com", "mixpanel.com", "segment.io", "segment.com", "heapanalytics.com",
    "kissmetrics.com", "analytics.tiktok.com", "pixel.spotify.com", "adeventtracker.spotify.com",
    "analytics.spotify.com", "agkn.com", "rlcdn.com", "crwdcntrl.net", "tapad.com",
    "liadm.com", "id5-sync.com", "clarity.ms", "mc.yandex.ru", "matomo.cloud",
    "stats.wp.com", "cxense.com", "permutive.com", "tynt.com", "parsely.com",
    "nr-data.net", "bugsnag.com", "connect.facebook.net", "pixel.advertising.com",
];

pub const MALWARE_DOMAINS: &[&str] = &[
    "coinhive.com", "coin-hive.com", "cryptoloot.pro", "crypto-loot.com",
    "jsecoin.com", "minero.cc", "webminepool.com", "coinimp.com", "authedmine.com",
];

/// Built-in YouTube & web ABP-style path/cosmetic rules (safe for playback).
const BUILTIN_ABP_RULES: &[&str] = &[
    "||youtube.com/pagead/$third-party",
    "||youtube.com/api/stats/ads",
    "||youtube.com/ptracking",
    "||youtube.com/get_midroll_",
    "||doubleclick.net/pagead/",
    "||googleads.g.doubleclick.net^",
    "||static.doubleclick.net^",
    "||googlesyndication.com/pagead/",
    "||pagead2.googlesyndication.com^",
    "youtube.com##.ytp-ad-overlay-container",
    "youtube.com##.ytp-ad-image-overlay",
    "youtube.com##ytd-ad-slot-renderer",
    "youtube.com##ytd-in-feed-ad-layout-renderer",
    "youtube.com##ytd-banner-promo-renderer",
    "youtube.com##ytd-promoted-sparkles-web-renderer",
    "youtube.com##ytd-display-ad-renderer",
    "youtube.com##ytd-companion-slot-renderer",
    "youtube.com###masthead-ad",
    "youtube.com###player-ads",
    "spotify.com##[data-testid=\"ad-slot-container\"]",
    "spotify.com##[data-testid=\"hpto-container\"]",
];

/// Single shared Stride Shield filter engine backed by Brave's `adblock-rust`.
pub struct FilterEngine {
    engine: Engine,
    tracker_set: HashSet<String>,
    malware_set: HashSet<String>,
    paused: Vec<String>,
    rule_total: usize,
    pub block_trackers: bool,
    pub block_malware: bool,
    pub cosmetic_enabled: bool,
}

impl Default for FilterEngine {
    fn default() -> Self {
        Self::from_config(&ShieldConfig::with_defaults())
    }
}

impl FilterEngine {
    pub fn from_config(cfg: &ShieldConfig) -> Self {
        Self::build(cfg, None)
    }

    pub fn build(cfg: &ShieldConfig, extra_rules: Option<&str>) -> Self {
        let mut fs = FilterSet::new(false);
        let opts = ParseOptions::default();
        let mut count = 0usize;

        let mut ad_text = String::new();
        for d in AD_DOMAINS {
            ad_text.push_str(&format!("||{d}^\n"));
            count += 1;
        }
        fs.add_filter_list(ad_text, opts);

        if cfg.block_trackers {
            let mut tr_text = String::new();
            for d in TRACKER_DOMAINS {
                tr_text.push_str(&format!("||{d}^$third-party\n"));
                count += 1;
            }
            fs.add_filter_list(tr_text, opts);
        }
        if cfg.block_malware {
            let mut mw_text = String::new();
            for d in MALWARE_DOMAINS {
                mw_text.push_str(&format!("||{d}^\n"));
                count += 1;
            }
            fs.add_filter_list(mw_text, opts);
        }

        let mut add_lines = |lines: &mut dyn Iterator<Item = &str>| {
            let mut text = String::new();
            for l in lines.map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('!') && !l.starts_with('[')) {
                text.push_str(l);
                text.push('\n');
                count += 1;
            }
            if !text.is_empty() {
                fs.add_filter_list(text, opts);
            }
        };

        add_lines(&mut BUILTIN_ABP_RULES.iter().copied());
        if let Some(text) = extra_rules {
            add_lines(&mut text.lines());
        }
        add_lines(&mut cfg.custom_block.iter().map(|s| s.as_str()));

        let mut allow_text = String::new();
        for r in &cfg.custom_allow {
            let r = r.trim();
            if r.is_empty() {
                continue;
            }
            if r.starts_with("@@") {
                allow_text.push_str(r);
            } else {
                allow_text.push_str(&format!("@@||{r}^"));
            }
            allow_text.push('\n');
            count += 1;
        }
        if !allow_text.is_empty() {
            fs.add_filter_list(allow_text, opts);
        }

        let engine = Engine::new_with_filter_set(fs);
        Self {
            engine,
            tracker_set: TRACKER_DOMAINS.iter().map(|s| (*s).to_string()).collect(),
            malware_set: MALWARE_DOMAINS.iter().map(|s| (*s).to_string()).collect(),
            paused: cfg.paused_sites.clone(),
            rule_total: count,
            block_trackers: cfg.block_trackers,
            block_malware: cfg.block_malware,
            cosmetic_enabled: cfg.cosmetic_enabled,
        }
    }

    /// Check a network request using Brave's `adblock-rust` engine (in-memory only, zero I/O).
    pub fn check_typed(&self, req_url: &str, page_url: &str, req_type: &str) -> Option<BlockCategory> {
        if !page_url.is_empty() && store::on_site(&self.paused, page_url) {
            return None;
        }
        let source = if page_url.is_empty() { req_url } else { page_url };
        let req = Request::new(req_url, source, req_type, "GET").ok()?;
        let res = self.engine.check_network_request(&req);
        if res.filter.is_none() || res.exception.is_some() {
            return None;
        }
        let host = host_of(req_url).to_ascii_lowercase();
        if self.block_malware && matches_set(&self.malware_set, &host) {
            return Some(BlockCategory::Malware);
        }
        if self.block_trackers && matches_set(&self.tracker_set, &host) {
            return Some(BlockCategory::Tracker);
        }
        Some(BlockCategory::Ad)
    }

    /// Convenience wrapper defaulting resource type to `other`.
    pub fn check(&self, req_url: &str, page_url: &str) -> Option<BlockCategory> {
        self.check_typed(req_url, page_url, "other")
    }

    /// Query domain-specific CSS hiding selectors from `adblock-rust`.
    pub fn cosmetic_selectors(&self, page_url: &str) -> Vec<String> {
        if !self.cosmetic_enabled || store::on_site(&self.paused, page_url) {
            return Vec::new();
        }
        self.engine.url_cosmetic_resources(page_url).hide_selectors.into_iter().collect()
    }

    /// Serialize compiled filter engine bytes for fast startup caching (`filters.dat`).
    pub fn serialize(&self) -> Vec<u8> {
        self.engine.serialize()
    }

    /// Restore compiled engine from cached bytes (returns true on success).
    pub fn load_cache(&mut self, data: &[u8]) -> bool {
        self.engine.deserialize(data).is_ok()
    }

    /// Total rules loaded into the active engine.
    pub fn rule_count(&self) -> usize {
        self.rule_total
    }
}

fn matches_set(set: &HashSet<String>, host: &str) -> bool {
    let mut cur = host;
    loop {
        if set.contains(cur) {
            return true;
        }
        match cur.split_once('.') {
            Some((_, rest)) if rest.contains('.') => cur = rest,
            _ => return false,
        }
    }
}

/// Layered cosmetic hiding + YouTube/Spotify ad-response pruning scriptlet.
/// Uses Brave/uBlock-style property & JSON pruning (`ytInitialPlayerResponse`, `JSON.parse`,
/// `Response.prototype.json`) BEFORE playback starts, plus a lightweight MutationObserver
/// fallback on `.html5-video-player` (ZERO permanent `setInterval` loops).
pub const COSMETIC_JS: &str = r#"(()=>{try{
var h=location.hostname,yt=/(^|\.)youtube(-nocookie)?\.com$/.test(h),sp=/(^|\.)spotify\.com$/.test(h);
var css='ins.adsbygoogle,.adsbygoogle,[data-ad-client],[data-ad-slot],[id^="google_ads_"],[id^="div-gpt-ad"],[id^="gpt-"],iframe[src*="googlesyndication"],iframe[src*="doubleclick"],iframe[src*="adservice"],iframe[src*="/ads/"],.ad-banner,.ad-container,.ad-wrapper,.ad-slot,.adslot,.advertisement,[class*="sponsored-ad"],[data-testid="ad-slot"]{display:none!important}';
if(yt)css+=' .video-ads,.ytp-ad-module,.ytp-ad-overlay-container,.ytp-ad-image-overlay,.ytp-ad-player-overlay,.ytp-ad-player-overlay-layout,.ytp-paid-content-overlay,ytd-ad-slot-renderer,ytd-in-feed-ad-layout-renderer,ytd-banner-promo-renderer,ytd-promoted-sparkles-web-renderer,ytd-promoted-video-renderer,ytd-display-ad-renderer,ytd-companion-slot-renderer,ytd-player-legacy-desktop-watch-ads-renderer,ytd-statement-banner-renderer,#masthead-ad,#player-ads,ytmusic-mealbar-promo-renderer,ytd-ad-inline-playback-meta-block{display:none!important}';
if(sp)css+=' [data-testid="ad-slot-container"],[data-testid="hpto-container"],[aria-label="Advertisement"]{display:none!important}';
var sheet=null;try{sheet=new CSSStyleSheet();sheet.replaceSync(css);}catch(e){sheet=null;}
var mount=function(){try{if(sheet){var l=document.adoptedStyleSheets;if(l.indexOf(sheet)<0)document.adoptedStyleSheets=Array.from(l).concat(sheet);return;}}catch(e){}
try{var root=document.head||document.documentElement;if(!root||document.getElementById("stride-cosmetic-css"))return;var s=document.createElement("style");s.id="stride-cosmetic-css";s.textContent=css;root.appendChild(s);}catch(e){}};
mount();
if(document.readyState==="loading"){document.addEventListener("DOMContentLoaded",mount,{once:true});}
if(yt){
 var scrub=function(o){
  if(!o||typeof o!=="object")return o;
  try{
   delete o.adPlacements;
   delete o.adSlots;
   delete o.playerAds;
   delete o.adBreakHeartbeatParams;
   if(o.playerResponse&&typeof o.playerResponse==="object")scrub(o.playerResponse);
   if(Array.isArray(o.onResponseReceivedEndpoints)){
    for(var i=0;i<o.onResponseReceivedEndpoints.length;i++){
     var ep=o.onResponseReceivedEndpoints[i];
     if(ep&&ep.playerResponse)scrub(ep.playerResponse);
    }
   }
  }catch(e){}
  return o;
 };
 var has=function(r){return r&&typeof r==="object"&&(r.adPlacements||r.adSlots||r.playerAds||r.adBreakHeartbeatParams||r.playerResponse);};
 try{
  var _y;
  Object.defineProperty(window,"ytInitialPlayerResponse",{
   configurable:true,
   get:function(){return _y;},
   set:function(v){_y=scrub(v);}
  });
 }catch(e){}
 try{
  var JP=JSON.parse;
  JSON.parse=function(){
   var r=JP.apply(this,arguments);
   try{if(has(r))scrub(r);}catch(e){}
   return r;
  };
 }catch(e){}
 try{
  var RJ=Response.prototype.json;
  Response.prototype.json=function(){
   return RJ.apply(this,arguments).then(function(r){
    try{if(has(r))scrub(r);}catch(e){}
    return r;
   });
  };
 }catch(e){}
 // Event-driven SSAI fallback (no permanent setInterval): only fires when player class changes.
 var wasMuted=false;
 var checkAd=function(){
  try{
   var p=document.querySelector(".html5-video-player");
   if(!p)return;
   var v=p.querySelector("video");
   if(p.classList.contains("ad-showing")){
    if(v&&!v.muted){v.dataset.strideMuted="1";v.muted=true;}
    if(v&&isFinite(v.duration)&&v.duration>0&&v.currentTime<v.duration-0.1){
     try{v.currentTime=v.duration;}catch(e){}
    }
    var b=p.querySelector(".ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button,.ytp-ad-skip-button-container button");
    if(b)b.click();
    var o=p.querySelector(".ytp-ad-overlay-close-button,.ytp-ad-overlay-close-container button");
    if(o)o.click();
   }else if(v&&v.dataset&&v.dataset.strideMuted){
    v.muted=false;delete v.dataset.strideMuted;
   }
  }catch(e){}
 };
 var obs=null;
 var attach=function(){
  try{
   var p=document.querySelector(".html5-video-player");
   if(!p||p.dataset.strideObs)return;
   p.dataset.strideObs="1";
   checkAd();
   obs=new MutationObserver(checkAd);
   obs.observe(p,{attributes:true,attributeFilter:["class"],childList:true,subtree:true});
  }catch(e){}
 };
 if(document.readyState==="loading"){
  document.addEventListener("DOMContentLoaded",attach,{once:true});
 }else{attach();}
 document.addEventListener("yt-navigate-finish",function(){mount();attach();checkAd();});
 document.addEventListener("yt-player-updated",function(){attach();checkAd();});
}
if(sp){
 try{
  var AD=/\/(ads|ad-logic|gabo-receiver-service|slots)\b/i,F=window.fetch;
  window.fetch=function(u){
   try{
    var s=typeof u==="string"?u:(u&&u.url)||"";
    if(AD.test(s))return Promise.resolve(new Response("{}",{status:200,headers:{"content-type":"application/json"}}));
   }catch(e){}
   return F.apply(this,arguments);
  };
 }catch(e){}
}
}catch(e){}})()"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adblock_rust_network_and_allowlist() {
        let mut cfg = ShieldConfig::with_defaults();
        cfg.custom_block.push("||ads.example-block.com^".into());
        cfg.custom_allow.push("allowed.doubleclick.net".into());
        let eng = FilterEngine::from_config(&cfg);

        assert_eq!(eng.check_typed("https://pagead2.googlesyndication.com/pagead/js", "https://news.example.com", "script"), Some(BlockCategory::Ad));
        assert_eq!(eng.check_typed("https://www.google-analytics.com/collect", "https://news.example.com", "xmlhttprequest"), Some(BlockCategory::Tracker));
        assert_eq!(eng.check_typed("https://coinhive.com/lib/coinhive.min.js", "https://sketchy.example.com", "script"), Some(BlockCategory::Malware));
        assert_eq!(eng.check_typed("https://ads.example-block.com/x.js", "https://site.com", "script"), Some(BlockCategory::Ad));
        assert_eq!(eng.check_typed("https://allowed.doubleclick.net/ok", "https://site.com", "script"), None);
        // Same-site tracker not blocked by $third-party rule.
        assert_eq!(eng.check_typed("https://analytics.spotify.com/event", "https://open.spotify.com", "xmlhttprequest"), None);
        // Legitimate YouTube watch URL never blocked.
        assert_eq!(eng.check_typed("https://www.youtube.com/watch?v=1", "https://www.youtube.com", "document"), None);
    }

    #[test]
    fn adblock_rust_cosmetic_and_cache() {
        let cfg = ShieldConfig::with_defaults();
        let eng = FilterEngine::from_config(&cfg);
        let selectors = eng.cosmetic_selectors("https://www.youtube.com/watch?v=abc");
        assert!(!selectors.is_empty());

        let bytes = eng.serialize();
        assert!(!bytes.is_empty());
        let mut eng2 = FilterEngine::from_config(&ShieldConfig::default());
        assert!(eng2.load_cache(&bytes));
        assert_eq!(eng2.check_typed("https://pagead2.googlesyndication.com/x", "https://news.com", "script"), Some(BlockCategory::Ad));
    }

    #[test]
    fn per_site_pause_works() {
        let mut cfg = ShieldConfig::with_defaults();
        assert!(cfg.toggle_site("https://www.example.com/page"));
        let eng = FilterEngine::from_config(&cfg);
        assert_eq!(eng.check_typed("https://doubleclick.net/ad", "https://example.com/page", "script"), None);
        assert!(!cfg.toggle_site("https://example.com/"));
    }

    #[test]
    fn config_round_trip() {
        let dir = std::env::temp_dir().join(format!("stride-adblock-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut cfg = ShieldConfig::with_defaults();
        cfg.paused_sites.push("example.com".into());
        cfg.total_ads = 42;
        assert!(cfg.save(&dir));
        let loaded = ShieldConfig::load(&dir);
        assert_eq!(loaded.paused_sites, vec!["example.com"]);
        assert_eq!(loaded.total_ads, 42);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
