// Export only an artifact that belongs to the currently displayed source/settings.
export function currentArtifact({ revision, rendered, busy, last, templateId, paper }) {
  return !busy && Boolean(last?.ok) && revision === rendered
    && (templateId === undefined || last.template_id === templateId)
    && (paper === undefined || last.paper === undefined || last.paper === paper);
}
export function validSettings({pages,font_size,paper}) {
  return Number.isInteger(pages)&&pages>=1&&pages<=20&&Number.isFinite(font_size)&&font_size>=8&&font_size<=18&&Number.isInteger(font_size*2)&&(paper===undefined||paper==='a4'||paper==='letter');
}
