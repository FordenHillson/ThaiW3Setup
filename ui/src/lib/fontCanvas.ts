import {
  CHOICES_BASE_W,
  CHOICES_FONT_PX,
  CHOICES_RIGHT_X,
  CHOICES_STEP_Y,
  CHOICES_TOP_Y,
  clampChoiceScale,
  clampSubWidth,
  computeHudGeometry,
  DIALOG_CENTER_Y,
  HudElementKey,
  HudViewMode,
  LINE_PITCH,
  REF_H,
  REF_W,
  SAMPLE_CHOICES,
  SAMPLE_LINE_EN,
  SAMPLE_LINE_TH,
  SAMPLE_SPEAKER,
  SUB_BASE_Y,
  SUB_HALF_W,
} from "./hudMath";
import type { FontAtlas, InstallOptions } from "./types";

const FALLBACK_FONT_FAMILY = '"IBM Plex Sans Thai", "Noto Sans Thai", "Sarabun", system-ui, sans-serif';

export interface StyledSegment {
  text: string;
  color: string;
}

function measureAtlasText(atlas: FontAtlas | null, text: string, px: number): number {
  if (!atlas || px <= 0) return text.length * px * 0.45;
  const scale = px / atlas.em;
  let w = 0;
  for (const ch of text) {
    const code = ch.codePointAt(0) ?? 32;
    const g = atlas.glyphs[code] ?? atlas.glyphs[32];
    w += (g ? g.advance : atlas.em * 0.45) * scale;
  }
  return w;
}

function drawAtlasRun(
  ctx: CanvasRenderingContext2D,
  atlas: FontAtlas | null,
  segments: StyledSegment[],
  centerX: number,
  baselineY: number,
  px: number,
  maxWidth: number,
): void {
  const fullText = segments.map((s) => s.text).join("");
  if (!atlas || Object.keys(atlas.glyphs).length === 0) {
    ctx.save();
    ctx.font = `500 ${px}px ${FALLBACK_FONT_FAMILY}`;
    ctx.textBaseline = "alphabetic";
    ctx.textAlign = "left";
    const totalW = ctx.measureText(fullText).width;
    const fitScale = totalW > maxWidth && totalW > 0 ? maxWidth / totalW : 1;
    let x = centerX - (totalW * fitScale) / 2;
    for (const seg of segments) {
      const segW = ctx.measureText(seg.text).width * fitScale;
      ctx.save();
      ctx.translate(x, baselineY);
      ctx.scale(fitScale, 1);
      ctx.lineWidth = Math.max(2, px * 0.09);
      ctx.strokeStyle = "rgba(0, 0, 0, 0.88)";
      ctx.lineJoin = "round";
      ctx.strokeText(seg.text, 0, 0);
      ctx.fillStyle = seg.color;
      ctx.fillText(seg.text, 0, 0);
      ctx.restore();
      x += segW;
    }
    ctx.restore();
    return;
  }

  const rawW = measureAtlasText(atlas, fullText, px);
  const fitScale = rawW > maxWidth && rawW > 0 ? maxWidth / rawW : 1;
  const scale = (px / atlas.em) * fitScale;
  let cursorX = centerX - (rawW * fitScale) / 2;

  ctx.save();
  for (const seg of segments) {
    for (const ch of seg.text) {
      const code = ch.codePointAt(0) ?? 32;
      const glyph = atlas.glyphs[code];
      if (!glyph) {
        cursorX += atlas.em * 0.45 * scale;
        continue;
      }
      if (glyph.contours.length > 0) {
        ctx.save();
        ctx.translate(cursorX, baselineY);
        ctx.scale(scale, scale);
        ctx.beginPath();
        for (const contour of glyph.contours) {
          if (contour.length < 2) continue;
          ctx.moveTo(contour[0][0], contour[0][1]);
          for (let i = 1; i < contour.length; i++) {
            ctx.lineTo(contour[i][0], contour[i][1]);
          }
          ctx.closePath();
        }
        ctx.fillStyle = "rgba(0, 0, 0, 0.88)";
        ctx.lineWidth = Math.max(120, atlas.em * 0.08);
        ctx.lineJoin = "round";
        ctx.strokeStyle = "rgba(0, 0, 0, 0.88)";
        ctx.stroke();
        ctx.fillStyle = seg.color;
        ctx.fill("evenodd");
        ctx.restore();
      }
      cursorX += glyph.advance * scale;
    }
  }
  ctx.restore();
}

export function renderSubtitlePreview(
  canvas: HTMLCanvasElement,
  opts: InstallOptions,
  atlas: FontAtlas | null,
  bgImage?: HTMLImageElement | null,
): void {
  const dpr = window.devicePixelRatio || 1;
  const rect = canvas.getBoundingClientRect();
  const w = Math.max(300, Math.round(rect.width || canvas.clientWidth || 640));
  const h = Math.max(110, Math.round(rect.height || canvas.clientHeight || 130));
  if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
  }
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  ctx.save();
  ctx.scale(dpr, dpr);

  if (bgImage && bgImage.complete && bgImage.naturalWidth > 0) {
    const imgRatio = bgImage.naturalWidth / bgImage.naturalHeight;
    const canvasRatio = w / h;
    const drawW = canvasRatio > imgRatio ? w : h * imgRatio;
    const drawH = canvasRatio > imgRatio ? w / imgRatio : h;
    const drawX = (w - drawW) / 2;
    const drawY = (h - drawH) * 0.7;
    ctx.drawImage(bgImage, drawX, drawY, drawW, drawH);

    const vignette = ctx.createLinearGradient(0, 0, 0, h);
    vignette.addColorStop(0, "rgba(12, 12, 13, 0.52)");
    vignette.addColorStop(0.5, "rgba(12, 12, 13, 0.42)");
    vignette.addColorStop(1, "rgba(12, 12, 13, 0.78)");
    ctx.fillStyle = vignette;
    ctx.fillRect(0, 0, w, h);
  } else {
    const grad = ctx.createLinearGradient(0, 0, 0, h);
    grad.addColorStop(0, "#161518");
    grad.addColorStop(1, "#0c0c0d");
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, w, h);
  }

  const barW = Math.min(w - 24, (w - 32) * (clampSubWidth(opts.sub_width) / 100));
  ctx.strokeStyle = "rgba(242, 239, 233, 0.08)";
  ctx.lineWidth = 1;
  ctx.strokeRect((w - barW) / 2, 10, barW, h - 20);

  const scale = Math.min(1.38, Math.min(w / 920, h / 128) * 0.96);
  const px1 = Math.max(14, Math.round(opts.size1 * scale));
  const px2 = Math.max(12, Math.round(opts.size2 * scale));

  const speakerPrefix = opts.show_speaker_dialog ? `${SAMPLE_SPEAKER}: ` : "";
  const speakerColor = opts.speaker_colors ? opts.speaker_color_geralt : opts.color1;

  if (opts.mode === "double") {
    const firstIsThai = opts.thai_first;
    const mainSegs: StyledSegment[] = [
      ...(speakerPrefix ? [{ text: speakerPrefix, color: firstIsThai ? speakerColor : opts.color1 }] : []),
      { text: firstIsThai ? SAMPLE_LINE_TH : SAMPLE_LINE_EN, color: opts.color1 },
    ];
    const subSegs: StyledSegment[] = [
      { text: `[${firstIsThai ? SAMPLE_LINE_EN : SAMPLE_LINE_TH}]`, color: opts.color2 },
    ];
    const gap = Math.max(4, Math.round(px2 * 0.25));
    const y1 = h * 0.44;
    const y2 = y1 + px2 * LINE_PITCH + gap;
    drawAtlasRun(ctx, atlas, mainSegs, w / 2, y1, px1, barW - 20);
    drawAtlasRun(ctx, atlas, subSegs, w / 2, y2, px2, barW - 20);
  } else {
    const segs: StyledSegment[] = [
      ...(speakerPrefix ? [{ text: speakerPrefix, color: speakerColor }] : []),
      { text: SAMPLE_LINE_TH, color: opts.color1 },
    ];
    drawAtlasRun(ctx, atlas, segs, w / 2, h * 0.56, px1, barW - 20);
  }

  ctx.restore();
}

export type FontPreviewSlot = "dialog" | "title" | "book";

export function renderFontSlotPreview(
  canvas: HTMLCanvasElement,
  slot: FontPreviewSlot,
  opts: InstallOptions,
  atlas: FontAtlas | null,
  bgImage?: HTMLImageElement | null,
): void {
  if (slot === "dialog") {
    renderSubtitlePreview(canvas, opts, atlas, bgImage);
    return;
  }

  const dpr = window.devicePixelRatio || 1;
  const rect = canvas.getBoundingClientRect();
  const w = Math.max(300, Math.round(rect.width || canvas.clientWidth || 640));
  const h = Math.max(120, Math.round(rect.height || canvas.clientHeight || 140));
  if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
  }
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  ctx.save();
  ctx.scale(dpr, dpr);

  if (bgImage && bgImage.complete && bgImage.naturalWidth > 0) {
    const imgRatio = bgImage.naturalWidth / bgImage.naturalHeight;
    const canvasRatio = w / h;
    const drawW = canvasRatio > imgRatio ? w : h * imgRatio;
    const drawH = canvasRatio > imgRatio ? w / imgRatio : h;
    const drawX = (w - drawW) / 2;
    const drawY = (h - drawH) * 0.5;
    ctx.drawImage(bgImage, drawX, drawY, drawW, drawH);

    const vignette = ctx.createLinearGradient(0, 0, 0, h);
    vignette.addColorStop(0, "rgba(12, 12, 13, 0.50)");
    vignette.addColorStop(0.5, "rgba(12, 12, 13, 0.58)");
    vignette.addColorStop(1, "rgba(12, 12, 13, 0.86)");
    ctx.fillStyle = vignette;
    ctx.fillRect(0, 0, w, h);
  } else {
    const grad = ctx.createLinearGradient(0, 0, 0, h);
    grad.addColorStop(0, "#161518");
    grad.addColorStop(1, "#0c0c0d");
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, w, h);
  }

  const maxW = w - 48;
  const hScale = Math.max(1, Math.min(1.42, h / 138));
  if (slot === "title") {
    drawAtlasRun(
      ctx,
      atlas,
      [{ text: "กริฟฟินแห่งไวท์ออร์ชาร์ด", color: "#d4a238" }],
      w / 2,
      h * 0.48,
      Math.round(26 * hScale),
      maxW,
    );
    drawAtlasRun(
      ctx,
      atlas,
      [{ text: "อสูรกายครึ่งอินทรีครึ่งสิงโต · จุดอ่อน: สัญญาณอาร์ด", color: "#b5b0a6" }],
      w / 2,
      h * 0.76,
      Math.round(17 * hScale),
      maxW,
    );
  } else {
    drawAtlasRun(
      ctx,
      atlas,
      [{ text: "บันทึกแห่งคาเออร์ มอร์เฮน", color: "#d4a238" }],
      w / 2,
      h * 0.40,
      Math.round(21 * hScale),
      maxW,
    );
    drawAtlasRun(
      ctx,
      atlas,
      [{ text: "“ดาบเงินสำหรับอสูร ดาบเหล็กสำหรับมนุษย์”", color: "#f2efe9" }],
      w / 2,
      h * 0.70,
      Math.round(18 * hScale),
      maxW,
    );
  }

  ctx.restore();
}

export interface HudSceneOptions {
  viewMode?: HudViewMode;
  snappedCenterX?: boolean;
  draggingKey?: HudElementKey | null;
  selectionPulse?: number;
}

export function renderHudLayoutScene(
  canvas: HTMLCanvasElement,
  opts: InstallOptions,
  atlas: FontAtlas | null,
  bgImage: HTMLImageElement | null,
  selected: HudElementKey | null,
  hovered: HudElementKey | null,
  sceneOpts?: HudSceneOptions,
): void {
  const viewMode: HudViewMode = sceneOpts?.viewMode ?? "all";
  const showSub = viewMode === "all" || viewMode === "gameplay";
  const showDialog = viewMode === "all" || viewMode === "dialog";
  const showChoices = viewMode === "all" || viewMode === "dialog";

  const dpr = window.devicePixelRatio || 1;
  const rect = canvas.getBoundingClientRect();
  const cw = Math.max(480, Math.round(rect.width || canvas.clientWidth || 960));
  const ch = Math.round((cw * 9) / 16);
  if (canvas.width !== Math.round(cw * dpr) || canvas.height !== Math.round(ch * dpr)) {
    canvas.width = Math.round(cw * dpr);
    canvas.height = Math.round(ch * dpr);
  }
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  ctx.save();
  ctx.scale(dpr, dpr);

  const sx = cw / REF_W;
  const sy = ch / REF_H;

  if (bgImage && bgImage.complete && bgImage.naturalWidth > 0 && opts.layout_bg !== "gradient") {
    ctx.drawImage(bgImage, 0, 0, cw, ch);
    ctx.fillStyle = "rgba(12, 12, 13, 0.36)";
    ctx.fillRect(0, 0, cw, ch);
  } else {
    const grad = ctx.createLinearGradient(0, 0, cw, ch);
    grad.addColorStop(0, "#1c1b1f");
    grad.addColorStop(0.55, "#121214");
    grad.addColorStop(1, "#0c0c0d");
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, cw, ch);
  }

  // Subtle center & 85% baseline guides
  ctx.strokeStyle = "rgba(242, 239, 233, 0.07)";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(cw / 2, 0);
  ctx.lineTo(cw / 2, ch);
  ctx.moveTo(0, ch * 0.85);
  ctx.lineTo(cw, ch * 0.85);
  ctx.stroke();

  // Magnetic center snap indicator
  if (sceneOpts?.snappedCenterX) {
    ctx.save();
    ctx.strokeStyle = "rgba(212, 162, 56, 0.72)";
    ctx.lineWidth = 1.25;
    ctx.beginPath();
    ctx.moveTo(cw / 2, 0);
    ctx.lineTo(cw / 2, ch);
    ctx.stroke();

    const tagText = "X 0%";
    ctx.font = `600 11px ${FALLBACK_FONT_FAMILY}`;
    const tagW = ctx.measureText(tagText).width + 12;
    const tagX = cw / 2 - tagW / 2;
    const tagY = 10;
    ctx.fillStyle = "rgba(18, 18, 20, 0.92)";
    ctx.strokeStyle = "rgba(212, 162, 56, 0.72)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.roundRect(tagX, tagY, tagW, 20, 4);
    ctx.fill();
    ctx.stroke();
    ctx.fillStyle = "#d4a238";
    ctx.textBaseline = "middle";
    ctx.textAlign = "center";
    ctx.fillText(tagText, cw / 2, tagY + 10);
    ctx.restore();
  }

  const padX = 14 * sx;
  const padY = 10 * sy;
  const geo = computeHudGeometry(opts);

  // Ghost original position while dragging
  if (sceneOpts?.draggingKey) {
    const dKey = sceneOpts.draggingKey;
    const defaultGeo = computeHudGeometry({
      ...opts,
      sub_x: 0,
      sub_y: 0,
      dialog_x: 0,
      dialog_y: 0,
      choice_x: 0,
      choice_y: 0,
    });
    const gb = defaultGeo[dKey];
    ctx.save();
    ctx.strokeStyle = "rgba(242, 239, 233, 0.14)";
    ctx.lineWidth = 1;
    ctx.setLineDash([4, 4]);
    ctx.strokeRect(
      gb.x * sx - padX,
      gb.y * sy - padY,
      gb.w * sx + padX * 2,
      gb.h * sy + padY * 2,
    );
    ctx.restore();
  }

  const drawHandleBox = (
    key: HudElementKey,
    label: string,
    b: { x: number; y: number; w: number; h: number },
  ) => {
    const isSel = selected === key;
    const isHov = hovered === key;
    const pulse = isSel ? Math.max(0, Math.min(1, sceneOpts?.selectionPulse ?? 0)) : 0;
    const rx = b.x * sx - padX;
    const ry = b.y * sy - padY;
    const rw = b.w * sx + padX * 2;
    const rh = b.h * sy + padY * 2;

    ctx.save();
    if (!isSel && !isHov) {
      ctx.strokeStyle = "rgba(212, 162, 56, 0.22)";
      ctx.setLineDash([4, 4]);
    } else {
      ctx.strokeStyle = isSel ? "#d4a238" : "rgba(212, 162, 56, 0.65)";
      ctx.setLineDash([]);
    }
    ctx.lineWidth = isSel ? 1.5 + pulse * 1.25 : 1;
    ctx.fillStyle = isSel
      ? `rgba(212, 162, 56, ${(0.08 + pulse * 0.14).toFixed(3)})`
      : "rgba(12, 12, 13, 0.16)";
    ctx.fillRect(rx, ry, rw, rh);
    ctx.strokeRect(rx, ry, rw, rh);
    ctx.setLineDash([]);

    if (isSel || isHov) {
      const pillFontPx = Math.round(Math.max(11, Math.min(14, cw / 82)));
      ctx.font = `600 ${pillFontPx}px ${FALLBACK_FONT_FAMILY}`;
      const pillW = ctx.measureText(label).width + Math.round(pillFontPx * 1.3);
      const pillH = Math.round(pillFontPx * 1.8);
      const preferBelow = key === "dialog" && showSub;
      let pillX = Math.max(6, Math.min(cw - pillW - 6, rx));
      let pillY = ry >= pillH + 6 ? ry - pillH - 4 : ry + rh + 4;
      if (preferBelow) {
        if (ry + rh + pillH + 6 <= ch) {
          pillY = ry + rh + 4;
        } else if (rx >= pillW + 10) {
          pillX = rx - pillW - 6;
          pillY = Math.max(6, Math.min(ch - pillH - 4, ry + rh / 2 - pillH / 2));
        } else {
          pillY = ch - pillH - 2;
        }
      }

      ctx.fillStyle = "rgba(18, 18, 20, 0.90)";
      ctx.strokeStyle = isSel ? "rgba(212, 162, 56, 0.75)" : "rgba(242, 239, 233, 0.18)";
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.roundRect(pillX, pillY, pillW, pillH, 5);
      ctx.fill();
      ctx.stroke();

      ctx.fillStyle = isSel ? "#d4a238" : "#f2efe9";
      ctx.textBaseline = "middle";
      ctx.textAlign = "left";
      ctx.fillText(label, pillX + 7, pillY + pillH / 2);
    }
    ctx.restore();
  };

  if (showSub) drawHandleBox("sub", "ซับระหว่างเล่น", geo.sub);
  if (showDialog) drawHandleBox("dialog", "ซับฉากสนทนา", geo.dialog);
  if (showChoices) drawHandleBox("choices", "กล่องตัวเลือกบทสนทนา", geo.choices);

  const boxW = SUB_HALF_W * 2 * (clampSubWidth(opts.sub_width) / 100) * sx;
  const px1 = Math.max(9, opts.size1 * sy);
  const px2 = Math.max(8, opts.size2 * sy);

  if (showSub) {
    const subCx = (REF_W / 2 + (opts.sub_x / 100) * REF_W) * sx;
    const subCy = (SUB_BASE_Y + (opts.sub_y / 100) * REF_H) * sy;
    const spkSub = opts.show_speaker_sub ? "ซิริ: " : "";
    const spkSubColor = opts.speaker_colors ? opts.speaker_color_ciri : opts.color1;

    drawAtlasRun(
      ctx,
      atlas,
      [
        ...(spkSub ? [{ text: spkSub, color: spkSubColor }] : []),
        { text: "ต้องรีบไปจากที่นี่แล้ว เดี๋ยวมันจะตามมาทัน!", color: opts.color1 },
      ],
      subCx,
      opts.mode === "double" ? subCy - px2 * 0.18 : subCy + px1 * 0.34,
      px1,
      boxW - 12,
    );
    if (opts.mode === "double") {
      drawAtlasRun(
        ctx,
        atlas,
        [{ text: "[We need to get out of here before it catches up!]", color: opts.color2 }],
        subCx,
        subCy + px2 * LINE_PITCH * 0.9,
        px2,
        boxW - 12,
      );
    }
  }

  if (showDialog) {
    const dlgCx = (REF_W / 2 + (opts.dialog_x / 100) * REF_W) * sx;
    const dlgCy = (DIALOG_CENTER_Y + (opts.dialog_y / 100) * REF_H) * sy;
    const spkDlg = opts.show_speaker_dialog ? `${SAMPLE_SPEAKER}: ` : "";
    const spkDlgColor = opts.speaker_colors ? opts.speaker_color_geralt : opts.color1;
    drawAtlasRun(
      ctx,
      atlas,
      [
        ...(spkDlg ? [{ text: spkDlg, color: spkDlgColor }] : []),
        { text: SAMPLE_LINE_TH, color: opts.color1 },
      ],
      dlgCx,
      opts.mode === "double" ? dlgCy - px2 * 0.18 : dlgCy + px1 * 0.34,
      px1,
      boxW - 12,
    );
    if (opts.mode === "double") {
      drawAtlasRun(
        ctx,
        atlas,
        [{ text: `[${SAMPLE_LINE_EN}]`, color: opts.color2 }],
        dlgCx,
        dlgCy + px2 * LINE_PITCH * 0.9,
        px2,
        boxW - 12,
      );
    }
  }

  if (showChoices) {
    const sc = clampChoiceScale(opts.choice_scale) / 100;
    const chcRight = (CHOICES_RIGHT_X + (opts.choice_x / 100) * REF_W) * sx;
    const chcTop = (CHOICES_TOP_Y + (opts.choice_y / 100) * REF_H) * sy;
    const cPx = Math.max(11, CHOICES_FONT_PX * sc * sy);
    const cStep = CHOICES_STEP_Y * sc * sy;
    const cMaxW = CHOICES_BASE_W * sc * sx;

    SAMPLE_CHOICES.forEach((choice, idx) => {
      const color = idx === 0 ? "#ffd46b" : "#f2efe9";
      const rowY = chcTop + (idx + 0.85) * cStep;
      drawAtlasRun(
        ctx,
        atlas,
        [{ text: `${idx + 1}. ${choice}`, color }],
        chcRight - cMaxW / 2,
        rowY,
        cPx,
        cMaxW - 8,
      );
    });
  }

  ctx.restore();
}
