//! Anchored WitcherScript patcher for subtitle colour, size, speaker names, and HUD layout offsets.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use regex::{NoExpand, Regex};
use thiserror::Error;

pub const MODULES_REL: &str = "scripts/game/gui/hud/modules";
pub const SCRIPT_FILES: &[&str] = &[
    "hudModuleDialog.ws",
    "hudModuleOneliners.ws",
    "hudModuleQuests.ws",
    "hudModuleSubtitles.ws",
];
pub const DIALOG_SPEAKER_WAIT: f64 = 0.5;

#[derive(Debug, Error)]
#[error("{0}")]
pub struct PatchError(pub String);

#[derive(Debug, Clone)]
pub struct ScriptOptions {
    pub color1: String,
    pub color2: String,
    pub size1: i32,
    pub size2: i32,
    pub speaker_colors: bool,
    pub speaker_color_geralt: String,
    pub speaker_color_ciri: String,
    pub speaker_color_other: String,
    pub sub_x: f64,
    pub sub_y: f64,
    pub sub_width: i32,
    pub dialog_x: f64,
    pub dialog_y: f64,
    pub choice_x: f64,
    pub choice_y: f64,
    pub choice_scale: i32,
    pub show_speaker_dialog: bool,
    pub show_speaker_sub: bool,
}

impl Default for ScriptOptions {
    fn default() -> Self {
        Self {
            color1: "#FFFFFF".into(),
            color2: "#808080".into(),
            size1: 28,
            size2: 28,
            speaker_colors: true,
            speaker_color_geralt: "#5ACCF7".into(),
            speaker_color_ciri: "#FC5593".into(),
            speaker_color_other: "#F8FF56".into(),
            sub_x: 0.0,
            sub_y: 0.0,
            sub_width: 100,
            dialog_x: 0.0,
            dialog_y: 0.0,
            choice_x: 0.0,
            choice_y: 0.0,
            choice_scale: 100,
            show_speaker_dialog: true,
            show_speaker_sub: true,
        }
    }
}

fn fmt_num(value: f64) -> String {
    format!("{value:.1}")
}

const VARS_END: &str = "\t// mod thai\n\n";

const DIALOG_LINES: &str = concat!(
    "\t\t// mod thai\n",
    "\t\t// Flash resets the dialogue containers when a line shows; re-apply after UpdateScale.\n",
    "\t\tModThaiPlace( GetModuleFlash() );\n",
    "\t\ttext = StrReplaceAll(text, \"<br><br>[\", \"  [\");\n",
    "\t\ttext = StrReplaceAll(text, \"  [\", \"</FONT><FONT size = '\"+ IntToString( 27 + subtitleScale + (m_size2 - m_size_default) ) + \"' COLOR='\" + m_color2 + \"'><br>[\");\n",
    "\t\ttext = \"<FONT COLOR='\" + m_color1 + \"'>\" + text + \"</FONT>\";\n",
    "\t\t// mod thai\n",
);

const DIALOG_CHOICE: &str = concat!(
    "\t\t\t// mod thai\n",
    "\t\t\tlastSetChoices[ i ].description = StrReplaceAll(lastSetChoices[ i ].description, \"<br><br>[\", \"  [\");\n",
    "\t\t\tif(StrContains(lastSetChoices[ i ].description, \"  [\"))\n",
    "\t\t\t{\n",
    "\t\t\t\tlastSetChoices[ i ].description = StrReplaceAll(lastSetChoices[ i ].description, \"  [\", \" [\");\n",
    "\t\t\t}\n",
    "\t\t\t// mod thai\n",
);

const DIALOG_WITOLD: &str = "\t\t\ttext = \"<FONT COLOR='#F8FF55'>\" + GetLocStringByKeyExt(\"Witold\") + \": </FONT><FONT COLOR='#5ACCF6'>\" + text + \"</FONT>\";\n";
const DIALOG_WITOLD_HIDDEN: &str = "\t\t\ttext = \"<FONT COLOR='#5ACCF6'>\" + text + \"</FONT>\";\n";

const ONELINER: &str = concat!(
    "\t\t// mod thai\n",
    "\t\tvalue = StrReplaceAll(value, \"<br><br>[\", \"  [\");\n",
    "\t\tif(StrContains(value, \"  [\"))\n",
    "\t\t{\n",
    "\t\t\tvalue = StrReplaceAll(value, \"  [\", \"</FONT><FONT COLOR='\" + m_color2 + \"'><br>[\");\n",
    "\t\t\tvalue = \"<FONT COLOR='\" + m_color1 + \"'>\" + value + \"</FONT>\";\n",
    "\t\t}\n",
    "\t\t// mod thai\n\n",
);

const QUEST_NAME: &str = concat!(
    "\t\t// mod thai\n",
    "\t\tquestName = StrReplaceAll(questName, \"<br><br>[\", \"  [\");\n",
    "\t\tif(StrContains(questName, \"  [\"))\n",
    "\t\t{\n",
    "\t\t\tquestName = StrLeft(questName, StrFindFirst(questName, \"  [\"));\n",
    "\t\t}\n",
    "\t\t// mod thai\n\n",
);

const QUEST_OBJECTIVE: &str = concat!(
    "\t\t\t// mod thai\n",
    "\t\t\tif(StrContains(objectiveName, \"  \"))\n",
    "\t\t\t{\n",
    "\t\t\t\tobjectiveName = StrReplaceAll(objectiveName, \"  \", \" \");\n",
    "\t\t\t}\n",
    "\t\t\t// mod thai\n",
);

const SUB_SPLIT: &str = concat!(
    "\t\t// mod thai\n",
    "\t\thtmlString = StrReplaceAll(htmlString, \"<br><br>[\", \"  [\");\n",
    "\t\thtmlString = StrReplaceAll(htmlString, \"  [\", \"</FONT><FONT size = '\"+ IntToString( 27 + subScale + (m_size2 - m_size_default) ) + \"' COLOR='\" + m_color2 + \"'><br>[\");\n",
    "\t\t// mod thai\n",
);

const SUB_WITOLD: &str = "\t\t\tspeakerNameDisplayText = \"<FONT COLOR='#F8FF55'>\" + GetLocStringByKeyExt(\"Witold\")  + \": </FONT>\";\n";

const SUB_HIDE: &str = concat!(
    "\t\t\t// mod thai\n",
    "\t\t\tspeakerNameDisplayText = \"\";\n",
    "\t\t\t// mod thai\n",
);

const SUB_COLOR: &str = concat!(
    "\t\t// mod thai\n",
    "\t\thtmlString = \"<FONT COLOR='\" + m_color1 + \"'>\" + htmlString + \"</FONT>\";\n",
    "\t\t// mod thai\n",
);

const PLACE_RETURN: &str = concat!(
    "\t\t// mod thai\n",
    "\t\tif ( super.UpdateScale( scale, flashModule ) )\n",
    "\t\t{\n",
    "\t\t\tModThaiPlace( flashModule );\n",
    "\t\t\treturn true;\n",
    "\t\t}\n",
    "\t\tModThaiPlace( flashModule );\n",
    "\t\treturn false;\n",
    "\t\t// mod thai\n",
);

const SUB_WIDTH: &str = concat!(
    "\t\t// mod thai\n",
    "\t\tm_fxUpdateWidthSFF.InvokeSelfOneArg( FlashArgNumber( theGame.GetUIHorizontalFrameScale() * m_width_pct / 100.0 ) );\n",
    "\t\t// mod thai\n",
);

const DIALOG_SPEAKER_PLAIN: &str = "\t\tcolor = m_color1;";

const DIALOG_SPEAKER_TICK: &str = concat!(
    "\t\t// mod thai\n",
    "\t\tvar actor\t: CActor;\n",
    "\t\tvar prefix\t: string;\n\n",
    "\t\tif ( m_spk_wait > 0.0 && !m_hdr_on )\n",
    "\t\t{\n",
    "\t\t\tm_spk_wait = m_spk_wait - timeDelta;\n",
    "\t\t\tif ( m_spk_last == \"\" )\n",
    "\t\t\t{\n",
    "\t\t\t\tactor = ModThaiFindSpeaker();\n",
    "\t\t\t\tprefix = ModThaiSpeakerPrefix( actor );\n",
    "\t\t\t\tif ( prefix != \"\" )\n",
    "\t\t\t\t{\n",
    "\t\t\t\t\tm_spk_wait = 0.0;\n",
    "\t\t\t\t\tm_spk_last = prefix;\n",
    "\t\t\t\t\tm_spk_actor = actor;\n",
    "\t\t\t\t\tm_fxSentenceSetSFF.InvokeSelfOneArg( FlashArgString( prefix + m_spk_text ) );\n",
    "\t\t\t\t}\n",
    "\t\t\t}\n",
    "\t\t\telse if ( !m_spk_actor || !m_spk_actor.IsSpeaking() )\n",
    "\t\t\t{\n",
    "\t\t\t\tactor = ModThaiFindSpeaker();\n",
    "\t\t\t\tprefix = ModThaiSpeakerPrefix( actor );\n",
    "\t\t\t\tif ( prefix != \"\" && prefix != m_spk_last )\n",
    "\t\t\t\t{\n",
    "\t\t\t\t\tm_spk_wait = 0.0;\n",
    "\t\t\t\t\tm_spk_last = prefix;\n",
    "\t\t\t\t\tm_spk_actor = actor;\n",
    "\t\t\t\t\tm_fxSentenceSetSFF.InvokeSelfOneArg( FlashArgString( prefix + m_spk_text ) );\n",
    "\t\t\t\t}\n",
    "\t\t\t}\n",
    "\t\t}\n",
    "\t\tModThaiPlace( GetModuleFlash() );\n",
    "\t\tModThaiHeaderTick();\n",
    "\t\t// mod thai\n",
);

const DIALOG_SPEAKER_SET: &str = "\t\t// mod thai\n\t\tModThaiSentenceSet( text, alternativeUI );\n\t\t// mod thai\n";
const DIALOG_PREVIOUS_SAME: &str = "\t\t// mod thai\n\t\tm_prev_same = ( text == m_spk_raw );\n\t\t// mod thai\n";
const DIALOG_PREVIOUS_SET: &str = "\t\t// mod thai\n\t\tModThaiPreviousSet( text );\n\t\t// mod thai\n";
const DIALOG_CHOICES_ALT: &str = "\t\t// mod thai\n\t\tm_choices_alt = alternativeUI;\n\t\t// mod thai\n";
const DIALOG_CHOICES_HEADER: &str = "\t\t// mod thai\n\t\tModThaiHeaderSet( choices.Size() > 0 );\n\t\t// mod thai\n";
const DIALOG_CHOICES_PLACE: &str = "\t\t// mod thai\n\t\tModThaiPlace( GetModuleFlash() );\n\t\t// mod thai\n";
const DIALOG_CHOICE_ACCEPTED: &str = "\t\t\t// mod thai\n\t\t\tModThaiHeaderOff();\n\t\t\t// mod thai\n";
const DIALOG_TIMEOUT_HIDE: &str = "\t\t// mod thai\n\t\tModThaiHeaderOff();\n\t\t// mod thai\n";
const DIALOG_SENTENCE_HIDE: &str = "\t\t// mod thai\n\t\tif ( !ep1hack )\n\t\t{\n\t\t\tm_sent_on = false;\n\t\t}\n\t\tm_spk_wait = 0.0;\n\t\t// mod thai\n";

fn vars_color(o: &ScriptOptions) -> String {
    format!(
        "\t// mod thai\n\tprivate var m_color1\t\t: string;\n\tprivate var m_color2\t\t: string;\n\tdefault m_color1 = \"{}\";\n\tdefault m_color2 = \"{}\";\n",
        o.color1, o.color2
    )
}

fn vars_size(o: &ScriptOptions) -> String {
    format!(
        "\tprivate var m_size_default\t: int;\n\tprivate var m_size1\t\t\t: int;\n\tprivate var m_size2\t\t\t: int;\n\tdefault m_size_default\t = 28;\n\tdefault m_size1\t = {};\n\tdefault m_size2\t = {};\n",
        o.size1, o.size2
    )
}

fn vars_width(width: i32) -> String {
    format!(
        "\tprivate var m_width_pct\t\t: float;\n\tdefault m_width_pct = {};\n",
        fmt_num(f64::from(width))
    )
}

fn place_fn(off_x: f64, off_y: f64) -> String {
    format!(
        "\t// mod thai\n\tprivate var m_off_x\t\t\t: float;\n\tprivate var m_off_y\t\t\t: float;\n\tprivate var m_base_x\t\t: float;\n\tprivate var m_base_y\t\t: float;\n\tprivate var m_base_set\t\t: bool;\n\tdefault m_off_x = {};\n\tdefault m_off_y = {};\n\n\tprivate function ModThaiPlace( flashModule : CScriptedFlashSprite )\n\t{{\n\t\tif ( !m_base_set )\n\t\t{{\n\t\t\tm_base_x = flashModule.GetX();\n\t\t\tm_base_y = flashModule.GetY();\n\t\t\tm_base_set = true;\n\t\t}}\n\t\tflashModule.SetX( m_base_x + curResolutionWidth * m_off_x / 100.0 );\n\t\tflashModule.SetY( m_base_y + curResolutionHeight * m_off_y / 100.0 );\n\t}}\n\t// mod thai\n\n",
        fmt_num(off_x),
        fmt_num(off_y)
    )
}

fn dialog_place_fn(o: &ScriptOptions) -> String {
    format!(
        "\t// mod thai\n\tprivate var m_line_x\t\t: float;\n\tprivate var m_line_y\t\t: float;\n\tprivate var m_choice_x\t\t: float;\n\tprivate var m_choice_y\t\t: float;\n\tprivate var m_line_bx\t\t: float;\n\tprivate var m_line_by\t\t: float;\n\tprivate var m_choice_bx\t\t: float;\n\tprivate var m_choice_by\t\t: float;\n\tprivate var m_choice_pct\t: float;\n\tprivate var m_choice_bsx\t: float;\n\tprivate var m_choice_bsy\t: float;\n\tprivate var m_line_base_set\t\t: bool;\n\tprivate var m_choice_base_set\t: bool;\n\tdefault m_line_x = {};\n\tdefault m_line_y = {};\n\tdefault m_choice_x = {};\n\tdefault m_choice_y = {};\n\tdefault m_choice_pct = {};\n\n\tprivate function ModThaiPlace( flashModule : CScriptedFlashSprite )\n\t{{\n\t\tvar line\t: CScriptedFlashSprite;\n\t\tvar choices\t: CScriptedFlashSprite;\n\n\t\tline = flashModule.GetChildFlashSprite( \"mcSubtitlesContainer\" );\n\t\tchoices = flashModule.GetChildFlashSprite( \"mcOptionContainer\" );\n\t\tif ( line )\n\t\t{{\n\t\t\tif ( !m_line_base_set )\n\t\t\t{{\n\t\t\t\tm_line_bx = line.GetX();\n\t\t\t\tm_line_by = line.GetY();\n\t\t\t\tm_line_base_set = true;\n\t\t\t}}\n\t\t\tline.SetX( m_line_bx + curResolutionWidth * m_line_x / 100.0 );\n\t\t\tline.SetY( m_line_by + curResolutionHeight * m_line_y / 100.0 );\n\t\t}}\n\t\tif ( choices )\n\t\t{{\n\t\t\tif ( !m_choice_base_set )\n\t\t\t{{\n\t\t\t\tm_choice_bx = choices.GetX();\n\t\t\t\tm_choice_by = choices.GetY();\n\t\t\t\tm_choice_bsx = choices.GetXScale();\n\t\t\t\tm_choice_bsy = choices.GetYScale();\n\t\t\t\tm_choice_base_set = true;\n\t\t\t}}\n\t\t\tchoices.SetX( m_choice_bx + curResolutionWidth * m_choice_x / 100.0 );\n\t\t\tchoices.SetY( m_choice_by + curResolutionHeight * m_choice_y / 100.0 );\n\t\t\tchoices.SetXScale( m_choice_bsx * m_choice_pct / 100.0 );\n\t\t\tchoices.SetYScale( m_choice_bsy * m_choice_pct / 100.0 );\n\t\t}}\n\t}}\n\n\tprotected function UpdateScale( scale : float, flashModule : CScriptedFlashSprite ) : bool\n\t{{\n{PLACE_RETURN}\t}}\n\t// mod thai\n\n",
        fmt_num(o.dialog_x),
        fmt_num(o.dialog_y),
        fmt_num(o.choice_x),
        fmt_num(o.choice_y),
        fmt_num(f64::from(o.choice_scale)),
    )
}

fn dialog_speaker_fn(color_block: &str, wait: &str) -> String {
    format!(
        "\t// mod thai\n\tprivate var m_spk_raw\t\t: string;\n\tprivate var m_spk_text\t\t: string;\n\tprivate var m_spk_wait\t\t: float;\n\tprivate var m_spk_last\t\t: string;\n\tprivate var m_spk_actor\t\t: CActor;\n\tprivate var m_spk_unsure\t: bool;\n\tprivate var m_prev_same\t\t: bool;\n\tprivate var m_choices_alt\t: bool;\n\tprivate var m_sent_on\t\t: bool;\n\tprivate var m_hdr_on\t\t: bool;\n\tprivate var m_hdr_saved\t\t: bool;\n\tprivate var m_hdr_x0\t\t: float;\n\tprivate var m_hdr_y0\t\t: float;\n\tdefault m_spk_wait = 0.0;\n\tdefault m_spk_unsure = false;\n\tdefault m_sent_on = false;\n\n\tprivate function ModThaiFindSpeaker() : CActor\n\t{{\n\t\tvar actors\t: array< CActor >;\n\t\tvar i\t\t: int;\n\t\tvar other\t: CActor;\n\t\tvar prev\t: CActor;\n\n\t\tm_spk_unsure = false;\n\t\tother = NULL;\n\t\tprev = NULL;\n\t\tif ( thePlayer.IsSpeaking() )\n\t\t{{\n\t\t\tif ( thePlayer != m_spk_actor )\n\t\t\t\tother = thePlayer;\n\t\t\telse\n\t\t\t\tprev = thePlayer;\n\t\t}}\n\t\tactors = GetActorsInRange( thePlayer, 30.0 );\n\t\tfor ( i = 0; i < actors.Size(); i += 1 )\n\t\t{{\n\t\t\tif ( actors[ i ] != thePlayer && actors[ i ].IsSpeaking() )\n\t\t\t{{\n\t\t\t\tif ( actors[ i ] != m_spk_actor )\n\t\t\t\t{{\n\t\t\t\t\tif ( !other || other == thePlayer )\n\t\t\t\t\t\tother = actors[ i ];\n\t\t\t\t}}\n\t\t\t\telse\n\t\t\t\t{{\n\t\t\t\t\tprev = actors[ i ];\n\t\t\t\t}}\n\t\t\t}}\n\t\t}}\n\t\tif ( other )\n\t\t{{\n\t\t\treturn other;\n\t\t}}\n\t\tif ( prev )\n\t\t{{\n\t\t\tm_spk_unsure = true;\n\t\t\treturn prev;\n\t\t}}\n\t\treturn NULL;\n\t}}\n\n\tprivate function ModThaiSpeakerPrefix( actor : CActor ) : string\n\t{{\n\t\treturn ModThaiSpeakerLabel( actor, 27 + subtitleScale + (m_size1 - m_size_default) );\n\t}}\n\n\tprivate function ModThaiSpeakerLabel( actor : CActor, size : int ) : string\n\t{{\n\t\tvar speaker\t: string;\n\t\tvar color\t: string;\n\n\t\tif ( !actor )\n\t\t{{\n\t\t\treturn \"\";\n\t\t}}\n\t\tspeaker = actor.GetDisplayName();\n\t\tif ( ( speaker == \"\" || speaker == \" \" ) && actor == thePlayer )\n\t\t{{\n\t\t\tif ( thePlayer.IsCiri() )\n\t\t\t\tspeaker = GetLocStringByKeyExt( \"ciri\" );\n\t\t\telse\n\t\t\t\tspeaker = GetLocStringByKeyExt( \"geralt\" );\n\t\t}}\n\t\tif ( speaker == \"\" || speaker == \" \" )\n\t\t{{\n\t\t\treturn \"\";\n\t\t}}\n{color_block}\n\t\treturn \"<font size = '\" + IntToString( size ) + \"' ><FONT COLOR='\" + color + \"'>\" + speaker + \": </FONT></font>\";\n\t}}\n\n\tprivate function ModThaiSentenceSet( text : string, alternativeUI : bool )\n\t{{\n\t\tvar prefix\t: string;\n\t\tvar actor\t: CActor;\n\n\t\tm_spk_wait = 0.0;\n\t\tModThaiHeaderOff();\n\t\tif ( m_spk_raw == \"\" || alternativeUI || theGame.isDialogDisplayDisabled )\n\t\t{{\n\t\t\tm_sent_on = ( m_spk_raw != \"\" && !theGame.isDialogDisplayDisabled );\n\t\t\tm_fxSentenceSetSFF.InvokeSelfOneArg( FlashArgString( text ) );\n\t\t\tModThaiPlace( GetModuleFlash() );\n\t\t\treturn;\n\t\t}}\n\t\tm_sent_on = true;\n\t\tactor = ModThaiFindSpeaker();\n\t\tprefix = ModThaiSpeakerPrefix( actor );\n\t\tm_spk_last = prefix;\n\t\tm_spk_text = text;\n\t\tif ( actor )\n\t\t{{\n\t\t\tm_spk_actor = actor;\n\t\t}}\n\t\tif ( prefix == \"\" || m_spk_unsure )\n\t\t{{\n\t\t\tm_spk_wait = {wait};\n\t\t}}\n\t\tm_fxSentenceSetSFF.InvokeSelfOneArg( FlashArgString( prefix + text ) );\n\t\tModThaiPlace( GetModuleFlash() );\n\t}}\n\n\t// the line left on screen above the choices is the last one spoken, so it keeps that speaker\n\tprivate function ModThaiPreviousSet( line : string )\n\t{{\n\t\tif ( m_prev_same && !theGame.isDialogDisplayDisabled )\n\t\t{{\n\t\t\tline = m_spk_last + line;\n\t\t}}\n\t\tm_fxPreviousSentenceSetSFF.InvokeSelfOneArg( FlashArgString( line ) );\n\t\tModThaiPlace( GetModuleFlash() );\n\t}}\n\n\t// The choice box has no free text field, so the player's name borrows tfSubtitles, which is empty\n\t// while the choices are up, and moves it above the first choice. The list is laid out by flash\n\t// after the choices arrive, so the position is followed every tick.\n\tprivate function ModThaiHeaderSet( shown : bool )\n\t{{\n\t\tif ( !shown || m_choices_alt )\n\t\t{{\n\t\t\tModThaiHeaderOff();\n\t\t\treturn;\n\t\t}}\n\t\tm_spk_wait = 0.0;\n\t\tm_hdr_on = true;\n\t\tModThaiHeaderTick();\n\t}}\n\n\tprivate function ModThaiHeaderTick()\n\t{{\n\t\tvar root\t: CScriptedFlashSprite;\n\t\tvar box\t\t: CScriptedFlashSprite;\n\t\tvar choices\t: CScriptedFlashSprite;\n\t\tvar first\t: CScriptedFlashSprite;\n\t\tvar field\t: CScriptedFlashObject;\n\t\tvar label\t: CScriptedFlashTextField;\n\t\tvar header\t: string;\n\t\tvar size\t: int;\n\t\tvar sx\t\t: float;\n\t\tvar sy\t\t: float;\n\n\t\tif ( !m_hdr_on || m_sent_on )\n\t\t{{\n\t\t\treturn;\n\t\t}}\n\t\troot = GetModuleFlash();\n\t\tbox = root.GetChildFlashSprite( \"mcSubtitlesContainer\" );\n\t\tchoices = root.GetChildFlashSprite( \"mcOptionContainer\" );\n\t\tif ( !box || !choices )\n\t\t{{\n\t\t\treturn;\n\t\t}}\n\t\tfirst = choices.GetChildFlashSprite( \"mcOption1\" );\n\t\tfield = box.GetMemberFlashObject( \"tfSubtitles\" );\n\t\tlabel = box.GetChildFlashTextField( \"tfSubtitles\" );\n\t\tif ( !first || !field || !label )\n\t\t{{\n\t\t\treturn;\n\t\t}}\n\t\t// flash sprite scales are in percent\n\t\tsx = choices.GetXScale() / 100.0;\n\t\tsy = choices.GetYScale() / 100.0;\n\t\tsize = RoundF( ( 23 + choiceScale ) * sy );\n\t\theader = ModThaiSpeakerLabel( thePlayer, size );\n\t\tif ( header == \"\" )\n\t\t{{\n\t\t\treturn;\n\t\t}}\n\t\tif ( !m_hdr_saved )\n\t\t{{\n\t\t\tm_hdr_x0 = field.GetMemberFlashNumber( \"x\" );\n\t\t\tm_hdr_y0 = field.GetMemberFlashNumber( \"y\" );\n\t\t\tm_hdr_saved = true;\n\t\t}}\n\t\tfield.SetMemberFlashNumber( \"x\", choices.GetX() + first.GetX() * sx - box.GetX() - 2.0 );\n\t\tfield.SetMemberFlashNumber( \"y\", choices.GetY() + ( first.GetY() - 14.0 ) * sy - box.GetY() - size * 1.5 );\n\t\tfield.SetMemberFlashBool( \"visible\", true );\n\t\tfield.SetMemberFlashNumber( \"alpha\", 1.0 );\n\t\tlabel.SetTextHtml( \"<p align='left'>\" + header + \"</p>\" );\n\t}}\n\n\tprivate function ModThaiHeaderOff()\n\t{{\n\t\tvar box\t\t: CScriptedFlashSprite;\n\t\tvar field\t: CScriptedFlashObject;\n\t\tvar label\t: CScriptedFlashTextField;\n\n\t\tm_hdr_on = false;\n\t\tif ( !m_hdr_saved )\n\t\t{{\n\t\t\treturn;\n\t\t}}\n\t\tm_hdr_saved = false;\n\t\tbox = GetModuleFlash().GetChildFlashSprite( \"mcSubtitlesContainer\" );\n\t\tif ( !box )\n\t\t{{\n\t\t\treturn;\n\t\t}}\n\t\tlabel = box.GetChildFlashTextField( \"tfSubtitles\" );\n\t\tif ( label )\n\t\t{{\n\t\t\tlabel.SetTextHtml( \"\" );\n\t\t}}\n\t\tfield = box.GetMemberFlashObject( \"tfSubtitles\" );\n\t\tif ( field )\n\t\t{{\n\t\t\tfield.SetMemberFlashNumber( \"x\", m_hdr_x0 );\n\t\t\tfield.SetMemberFlashNumber( \"y\", m_hdr_y0 );\n\t\t}}\n\t}}\n\t// mod thai\n\n"
    )
}

#[derive(Clone, Copy)]
enum EditKind {
    Before,
    After,
    ReplaceLine,
    Sub,
}

struct Edit {
    kind: EditKind,
    anchor: &'static str,
    text: String,
    count: usize,
    optional: bool,
    replacement: &'static str,
}

impl Edit {
    fn before(anchor: &'static str, text: impl Into<String>) -> Self {
        Self {
            kind: EditKind::Before,
            anchor,
            text: text.into(),
            count: 1,
            optional: false,
            replacement: "",
        }
    }
    fn after(anchor: &'static str, text: impl Into<String>) -> Self {
        Self {
            kind: EditKind::After,
            anchor,
            text: text.into(),
            count: 1,
            optional: false,
            replacement: "",
        }
    }
    fn replace_line(anchor: &'static str, text: impl Into<String>) -> Self {
        Self {
            kind: EditKind::ReplaceLine,
            anchor,
            text: text.into(),
            count: 1,
            optional: false,
            replacement: "",
        }
    }
    fn sub(anchor: &'static str, replacement: &'static str, count: usize) -> Self {
        Self {
            kind: EditKind::Sub,
            anchor,
            text: String::new(),
            count,
            optional: false,
            replacement,
        }
    }
    fn with_count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }
    fn with_optional(mut self) -> Self {
        self.optional = true;
        self
    }
    fn with_replacement(mut self, replacement: &'static str) -> Self {
        self.replacement = replacement;
        self
    }
}

fn edits_for(name: &str, o: &ScriptOptions) -> Result<Vec<Edit>, PatchError> {
    let colors = vars_color(o);
    let sizes = vars_size(o);
    match name {
        "hudModuleDialog.ws" => {
            let mut edits = vec![
                Edit::before(
                    r"^\s*protected var lastSetChoices\s*:",
                    format!("{colors}{sizes}{VARS_END}"),
                ),
                Edit::before(
                    r"^\s*private var subtitleScale\s*:\s*int;",
                    dialog_place_fn(o),
                ),
                Edit::sub(
                    r"IntToString\( 27 \+ subtitleScale \)",
                    "IntToString( 27 + subtitleScale + (m_size1 - m_size_default) )",
                    2,
                ),
                Edit::before(
                    r"^\s*m_fxSentenceSetSFF\.InvokeSelfOneArg\( FlashArgString\( text \) \);",
                    DIALOG_LINES,
                ),
                Edit::before(
                    r"^\s*m_fxPreviousSentenceSetSFF\.InvokeSelfOneArg\( FlashArgString\( text \) \);",
                    DIALOG_LINES,
                ),
                Edit::after(
                    r"^\s*for \( i = 0; i < lastSetChoices\.Size\(\); i \+= 1 \)\s*$",
                    format!("{{\n{DIALOG_CHOICE}"),
                )
                .with_replacement("{"),
                Edit::before(
                    r#"^\s*flashValueStorage\.SetFlashArray\( "hud\.dialog\.choices", choiceFlashArray \);"#,
                    DIALOG_CHOICES_PLACE,
                ),
                Edit::after(
                    r#"^\s*flashValueStorage\.SetFlashArray\( "hud\.dialog\.choices", choiceFlashArray \);"#,
                    DIALOG_CHOICES_PLACE,
                ),
            ];
            let witold = r#"^\s*text = "<FONT COLOR='#5ACCF6'>" \+ GetLocStringByKeyExt\("Witold"\) \+ ": " \+ text \+ "</FONT>";"#;
            if !o.show_speaker_dialog {
                edits.extend([
                    Edit::replace_line(witold, DIALOG_WITOLD_HIDDEN).with_optional(),
                    Edit::after(
                        r"^\s*m_fxSentenceSetSFF\.InvokeSelfOneArg\( FlashArgString\( text \) \);",
                        DIALOG_CHOICES_PLACE,
                    ),
                    Edit::after(
                        r"^\s*m_fxPreviousSentenceSetSFF\.InvokeSelfOneArg\( FlashArgString\( text \) \);",
                        DIALOG_CHOICES_PLACE,
                    ),
                    Edit::after(
                        r"^\s*event OnTick\( timeDelta : float \)\s*$",
                        format!("{{\n{DIALOG_CHOICES_PLACE}"),
                    )
                    .with_replacement("{"),
                ]);
                return Ok(edits);
            }
            if o.speaker_colors {
                edits.push(Edit::replace_line(witold, DIALOG_WITOLD).with_optional());
            }
            let color_block = if o.speaker_colors {
                format!(
                    "\t\tif ( actor == thePlayer && thePlayer.IsCiri() )\n\t\t\tcolor = \"{}\";\n\t\telse if ( actor == thePlayer )\n\t\t\tcolor = \"{}\";\n\t\telse\n\t\t\tcolor = \"{}\";",
                    o.speaker_color_ciri, o.speaker_color_geralt, o.speaker_color_other
                )
            } else {
                DIALOG_SPEAKER_PLAIN.to_string()
            };
            edits.extend([
                Edit::replace_line(
                    r"^\s*m_fxSentenceSetSFF\.InvokeSelfOneArg\( FlashArgString\( text \) \);",
                    DIALOG_SPEAKER_SET,
                ),
                Edit::before(
                    r"^\s*function OnDialogSentenceSet\(",
                    dialog_speaker_fn(&color_block, &fmt_num(DIALOG_SPEAKER_WAIT)),
                ),
                Edit::after(
                    r"^\s*ep1hack = false;",
                    "\t\t// mod thai\n\t\tm_spk_raw = text;\n\t\t// mod thai\n",
                ),
                Edit::after(
                    r"^\s*event OnTick\( timeDelta : float \)\s*$",
                    format!("{{\n{DIALOG_SPEAKER_TICK}"),
                )
                .with_replacement("{"),
                Edit::before(r"^\s*if\(!ep1hack\)\s*$", DIALOG_SENTENCE_HIDE),
                Edit::after(
                    r"^\s*function OnDialogPreviousSentenceSet\( text : string \)\s*$",
                    format!("{{\n{DIALOG_PREVIOUS_SAME}"),
                )
                .with_replacement("{"),
                Edit::replace_line(
                    r"^\s*m_fxPreviousSentenceSetSFF\.InvokeSelfOneArg\( FlashArgString\( text \) \);",
                    DIALOG_PREVIOUS_SET,
                ),
                Edit::before(
                    r"^\s*SendDialogChoicesToUI\(choices, true\);",
                    DIALOG_CHOICES_ALT,
                ),
                Edit::before(
                    r#"^\s*flashValueStorage\.SetFlashArray\( "hud\.dialog\.choices", choiceFlashArray \);"#,
                    DIALOG_CHOICES_HEADER,
                ),
                Edit::after(
                    r"^\s*system\.SendSignal\( SSST_Accept, index \);",
                    DIALOG_CHOICE_ACCEPTED,
                )
                .with_count(2),
                Edit::after(
                    r"^\s*m_fxChoiceTimeoutHideSFF\.InvokeSelf\(\);",
                    DIALOG_TIMEOUT_HIDE,
                ),
            ]);
            Ok(edits)
        }
        "hudModuleOneliners.ws" => Ok(vec![
            Edit::before(
                r"^\s*private const var VISIBILITY_DISTANCE_SQUARED\s*:",
                format!("{colors}{VARS_END}"),
            ),
            Edit::before(r"^\s*oneliner\.m_Target = \( CActor \)target;", ONELINER),
        ]),
        "hudModuleQuests.ws" => Ok(vec![
            Edit::before(
                r"^\s*questLevelsCount = theGame\.questLevelsContainer\.Size\(\);",
                QUEST_NAME,
            ),
            Edit::after(
                r"^\s*objectiveName = GetLocStringById\( data\.objectiveEntry\.GetTitleStringId\(\) \);",
                QUEST_OBJECTIVE,
            ),
        ]),
        "hudModuleSubtitles.ws" => {
            let mut edits = vec![
                Edit::after(
                    r"^\s*private var m_fxUpdateWidthSFF\s*:\s*CScriptedFlashFunction;",
                    format!(
                        "\n{colors}{sizes}{}{}\n",
                        vars_width(o.sub_width),
                        VARS_END.trim_end_matches('\n')
                    ),
                ),
                Edit::before(
                    r"^\s*protected function UpdateScale\(",
                    place_fn(o.sub_x, o.sub_y),
                ),
                Edit::replace_line(
                    r"^\s*m_fxUpdateWidthSFF\.InvokeSelfOneArg\( FlashArgNumber\( theGame\.GetUIHorizontalFrameScale\(\) \) \);",
                    SUB_WIDTH,
                ),
                Edit::replace_line(
                    r"^\s*return super\.UpdateScale\( scale, flashModule \);",
                    PLACE_RETURN,
                ),
                Edit::after(
                    r"^\s*event\s+OnSubtitleAdded\(",
                    format!("{{\n{SUB_SPLIT}"),
                )
                .with_replacement("{"),
                Edit::sub(
                    r"IntToString\( 26 \+ subScale \)",
                    "IntToString( 26 + subScale + (m_size1 - m_size_default) )",
                    2,
                ),
                Edit::before(
                    r"^\s*m_fxAddSubtitleSFF\.InvokeSelfThreeArgs\(",
                    SUB_COLOR,
                ),
            ];
            if !o.show_speaker_sub {
                edits.extend([
                    Edit::before(
                        r#"^\s*if\(speakerNameDisplayText != "" && speakerNameDisplayText != " "\)"#,
                        SUB_HIDE,
                    ),
                    Edit::before(
                        r"^\s*m_fxAddSubtitleSFF\.InvokeSelfThreeArgs\(",
                        SUB_HIDE.replace("\t\t\t", "\t\t"),
                    ),
                ]);
            } else if o.speaker_colors {
                let sub_speaker = format!(
                    "\t\t\t// mod thai\n\t\t\tif(speakerNameDisplayText == \"Geralt\" || speakerNameDisplayText == GetLocStringByKeyExt(\"geralt\"))\n\t\t\t\tspeakerNameDisplayText = \"<FONT COLOR='{}'>\" + speakerNameDisplayText + \"</FONT>\";\n\t\t\telse if(speakerNameDisplayText == \"Ciri\" || speakerNameDisplayText == GetLocStringByKeyExt(\"ciri\"))\n\t\t\t\tspeakerNameDisplayText = \"<FONT COLOR='{}'>\" + speakerNameDisplayText + \"</FONT>\";\n\t\t\telse if(speakerNameDisplayText != \"\" && speakerNameDisplayText != \" \")\n\t\t\t\tspeakerNameDisplayText = \"<FONT COLOR='{}'>\" + speakerNameDisplayText + \"</FONT>\";\n\t\t\t// mod thai\n",
                    o.speaker_color_geralt, o.speaker_color_ciri, o.speaker_color_other
                );
                edits.push(
                    Edit::after(r#"^\s*htmlString = ": "\s*\+ htmlString;"#, sub_speaker)
                        .with_optional(),
                );
                edits.push(
                    Edit::replace_line(
                        r#"^\s*speakerNameDisplayText = "<FONT COLOR='#5ACCF6'>" \+ GetLocStringByKeyExt\("Witold"\)\s*\+ ": </FONT>";"#,
                        SUB_WITOLD,
                    )
                    .with_optional(),
                );
            }
            Ok(edits)
        }
        other => Err(PatchError(format!("no patch defined for {other}"))),
    }
}

pub fn patch_text(name: &str, source: &str, opts: &ScriptOptions) -> Result<String, PatchError> {
    let nl = if source.contains("\r\n") { "\r\n" } else { "\n" };
    let normalized = source.replace("\r\n", "\n");
    let mut lines: Vec<String> = normalized.split('\n').map(str::to_string).collect();

    for edit in edits_for(name, opts)? {
        let rx = Regex::new(edit.anchor)
            .map_err(|e| PatchError(format!("invalid regex {}: {e}", edit.anchor)))?;
        if matches!(edit.kind, EditKind::Sub) {
            let text = lines.join("\n");
            let count = rx.find_iter(&text).count();
            if (edit.count != 0 && count != edit.count) || count == 0 {
                if edit.optional {
                    continue;
                }
                return Err(PatchError(format!(
                    "{name}: expected {} matches for {:?}, found {count}",
                    edit.count, edit.anchor
                )));
            }
            let replaced = rx.replace_all(&text, NoExpand(edit.replacement));
            lines = replaced.split('\n').map(str::to_string).collect();
            continue;
        }

        let hits: Vec<usize> = lines
            .iter()
            .enumerate()
            .filter_map(|(i, line)| if rx.is_match(line) { Some(i) } else { None })
            .collect();
        if (edit.count != 0 && hits.len() != edit.count) || hits.is_empty() {
            if edit.optional {
                continue;
            }
            return Err(PatchError(format!(
                "{name}: expected {} matches for {:?}, found {}",
                edit.count,
                edit.anchor,
                hits.len()
            )));
        }

        for i in hits.into_iter().rev() {
            let mut block: Vec<String> = edit
                .text
                .trim_end_matches('\n')
                .split('\n')
                .map(str::to_string)
                .collect();
            match edit.kind {
                EditKind::Before => {
                    lines.splice(i..i, block);
                }
                EditKind::ReplaceLine => {
                    lines.splice(i..=i, block);
                }
                EditKind::After => {
                    if !edit.replacement.is_empty() {
                        let mut j = i + 1;
                        while j < lines.len() && lines[j].trim().is_empty() {
                            j += 1;
                        }
                        if j >= lines.len() || lines[j].trim() != edit.replacement {
                            return Err(PatchError(format!(
                                "{name}: expected '{}' after {:?}",
                                edit.replacement, edit.anchor
                            )));
                        }
                        let trimmed_start = lines[j].trim_start();
                        let indent = &lines[j][..lines[j].len() - trimmed_start.len()];
                        block[0] = format!("{indent}{}", block[0].trim());
                        lines.splice(i + 1..=j, block);
                    } else {
                        lines.splice(i + 1..i + 1, block);
                    }
                }
                EditKind::Sub => unreachable!(),
            }
        }
    }

    Ok(lines.join(nl))
}

enum ScriptEncoding {
    Utf16LeBom,
    Utf16BeBom,
    Latin1,
}

fn decode_script(raw: &[u8]) -> (String, ScriptEncoding) {
    if raw.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        (String::from_utf16_lossy(&units), ScriptEncoding::Utf16LeBom)
    } else if raw.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        (String::from_utf16_lossy(&units), ScriptEncoding::Utf16BeBom)
    } else {
        let text: String = raw.iter().map(|&b| b as char).collect();
        (text, ScriptEncoding::Latin1)
    }
}

fn encode_script(text: &str, enc: ScriptEncoding) -> Result<Vec<u8>, PatchError> {
    match enc {
        ScriptEncoding::Utf16LeBom => {
            let mut out = vec![0xFF, 0xFE];
            for u in text.encode_utf16() {
                out.extend_from_slice(&u.to_le_bytes());
            }
            Ok(out)
        }
        ScriptEncoding::Utf16BeBom => {
            let mut out = vec![0xFE, 0xFF];
            for u in text.encode_utf16() {
                out.extend_from_slice(&u.to_be_bytes());
            }
            Ok(out)
        }
        ScriptEncoding::Latin1 => {
            let mut out = Vec::with_capacity(text.len());
            for ch in text.chars() {
                let code = ch as u32;
                if code > 0xFF {
                    return Err(PatchError(format!(
                        "non-latin1 char in script output: {ch}"
                    )));
                }
                out.push(code as u8);
            }
            Ok(out)
        }
    }
}

pub fn build_scripts(
    game_scripts_modules: &Path,
    opts: &ScriptOptions,
) -> Result<HashMap<String, Vec<u8>>, PatchError> {
    let mut out = HashMap::new();
    for &name in SCRIPT_FILES {
        let src_path = game_scripts_modules.join(name);
        if !src_path.exists() {
            return Err(PatchError(format!(
                "ไม่พบไฟล์ script ของเกม: {}",
                src_path.display()
            )));
        }
        let raw = fs::read(&src_path).map_err(|e| PatchError(e.to_string()))?;
        let (text, enc) = decode_script(&raw);
        let patched = patch_text(name, &text, opts)?;
        out.insert(name.to_string(), encode_script(&patched, enc)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_game_scripts_patch_cleanly_in_all_branches_if_present() {
        let modules = Path::new(r"C:\Program Files (x86)\Steam\steamapps\common\The Witcher 3\content\content0\scripts\game\gui\hud\modules");
        if !modules.is_dir() {
            return;
        }
        for (spk_dialog, spk_sub, spk_colors) in [
            (true, true, true),
            (true, true, false),
            (false, false, false),
        ] {
            let opts = ScriptOptions {
                show_speaker_dialog: spk_dialog,
                show_speaker_sub: spk_sub,
                speaker_colors: spk_colors,
                ..Default::default()
            };
            let res = build_scripts(modules, &opts).unwrap();
            assert_eq!(res.len(), 4);
        }
    }
}
