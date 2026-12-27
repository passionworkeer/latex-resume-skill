import { createResumeEditor } from './rich-editor.js';
import '../skills/latex-resume/assets/editor/styles.css';
import './ui/paper.css';
import {mountShell} from './ui/shell.js';
import {el,button,templateCard} from './ui/components.js';
mountShell(document.getElementById('app'));
import { applyTemplate, fitPapers } from './layout.js';
import { currentArtifact, validSettings } from './state.js';
const $ = id => document.getElementById(id);
let editor, token='', value='', revision=0, saved=-1, rendered=-1, busy=false, last=null, timer, ticker, started=0, logos=[], templates=[], templateId='classic', paper='a4', sourceName='resume.md';
function error(message, log='') { $('error-box').hidden=false; $('error-message').textContent=message; $('error-log').textContent=log; }
const richControls=['bold-button','undo-button','redo-button','link-button','logo-toggle','selection-size','add-block'];
function mountEditor(source) {
 if(editor)editor.setMarkdown(source);
 else editor=createResumeEditor({element:$('editor-host'),source,logos,onChange:next=>{if(next===value)return;value=next;changed();},onSelection:selection,onError:message=>error('内容暂时无法保存，请检查提示。',message)});
 $('source-recovery').hidden=true;$('editor-host').hidden=false;
 for(const id of richControls)$(id).disabled=false;
}
function recoverSource(source,message) {
 $('editor-host').hidden=true;$('source-recovery').hidden=false;
 $('recovery-source').value=source;$('recovery-reason').textContent=message;
 for(const id of richControls)$(id).disabled=true;
}
function current() { return currentArtifact({revision,rendered,busy,last,templateId,paper}); }
function status() {
 $('save-state').textContent=saved===revision?'已保存':'正在保存…';
 $('preview-state').textContent=busy?`正在更新 · ${Math.floor((performance.now()-started)/1000)} 秒`:current()?'已同步':last?'等待更新':'准备预览';
 $('export-pdf').disabled=$('export-png').disabled=!current();$('build-button').disabled=!token||busy;
}
function changed() { revision++;$('error-box').hidden=true;status();clearTimeout(timer);timer=setTimeout(sync,650); }
function applyPaperStyle() { $('editor-host').dataset.template=templateId;applyTemplate($('editor-host'),templates.find(t=>t.id===templateId)?.layout,Number($('font-size').value),paper);scale(); }
function scale() {fitPapers($('editor-host'),$('preview-host'),$('zoom').value,paper);}
function showPages(result) {
 const fragment=document.createDocumentFragment();result.previews.forEach((url,i)=>{const figure=document.createElement('figure'),img=document.createElement('img'),caption=document.createElement('figcaption');img.onload=()=>{if($('linked-scroll').checked)$('preview-host').parentElement.scrollTop=$('editor-host').scrollTop;};img.src=url;img.alt=`简历第 ${i+1} 页`;caption.textContent=`第 ${i+1} 页 / 共 ${result.previews.length} 页`;figure.append(img,caption);fragment.append(figure);});
 $('preview-host').replaceChildren(fragment);$('page-count').textContent=`${result.previews.length} 页`;scale();if($('linked-scroll').checked)$('preview-host').parentElement.scrollTop=$('editor-host').scrollTop;
}
async function sync() {
 clearTimeout(timer);if(!token||busy)return;
 if(editor?.editor?.view?.composing){timer=setTimeout(sync,200);return;}
 const settings={pages:Number($('pages').value),font_size:Number($('font-size').value),template_id:templateId,paper};
 if(!validSettings(settings)){error('全文字号需为 8–18 pt，步进 0.5；预期页数需为 1–20 的整数。');return;}
 const requested=revision,snapshot=value;busy=true;rendered=-1;started=performance.now();ticker=setInterval(status,1000);$('error-box').hidden=true;status();
 try {
  const response=await fetch(snapshot.trim()?'/api/build':'/api/save',{method:'POST',headers:{'Content-Type':'application/json','X-Session-Token':token},body:JSON.stringify({source:snapshot,revision:requested,...settings})});
  const result=await response.json();if(result.source_saved===true)saved=requested;
  if(!response.ok||!result.ok)throw Object.assign(new Error(result.error||'预览生成失败'),{log:result.log||''});
  if(requested!==revision)return;
  if(!snapshot.trim()){$('preview-host').replaceChildren();$('page-count').textContent='';last=null;return;}
  if(!result.previews?.length||!result.pdf_url||result.revision!==requested||result.template_id!==settings.template_id)throw new Error('当前版本尚未生成完整预览，请重试。');
  last=result;rendered=requested;showPages(result);
 }catch(e){if(requested===revision)error(e.message,e.log||'');}
 finally{busy=false;clearInterval(ticker);status();if(requested!==revision)timer=setTimeout(sync,150);}
}
function download(url,name){const a=document.createElement('a');a.href=url;a.download=name;document.body.append(a);a.click();a.remove();}
$('download-source').onclick=()=>{const url=URL.createObjectURL(new Blob([value],{type:'text/markdown;charset=utf-8'}));download(url,sourceName.replace(/\.(md|markdown)$/i,'')+'.md');setTimeout(()=>URL.revokeObjectURL(url),1000);};
$('export-pdf').onclick=()=>{if(current())download(last.pdf_url,'resume.pdf');};
$('export-png').onclick=()=>{if(current())download(last.previews.length===1?last.previews[0]+'?download=1':`/builds/${last.build_id}/previews.zip`,last.previews.length===1?'resume.png':'resume-previews.zip');};
let scrollOwner=null,scrollRelease;
function linkScroll(from,to){if(!$('linked-scroll').checked||scrollOwner===to)return;scrollOwner=from;to.scrollTop=from.scrollTop;to.scrollLeft=from.scrollLeft;clearTimeout(scrollRelease);scrollRelease=setTimeout(()=>{scrollOwner=null;},100);}
$('editor-host').addEventListener('scroll',()=>linkScroll($('editor-host'),$('preview-host').parentElement));
$('preview-host').parentElement.addEventListener('scroll',()=>linkScroll($('preview-host').parentElement,$('editor-host')));
$('build-button').onclick=sync;$('pages').oninput=changed;$('zoom').onchange=scale;
$('font-size').onchange=()=>{applyPaperStyle();changed();};
$('paper-size').onchange=()=>{paper=$('paper-size').value;applyPaperStyle();changed();};
let templateFilter='all';
let thumbnailLanguage='zh';
const categoryTabs=['all','finance','academic','general'];
const categoryNames={all:'全部模板',finance:'金融量化',academic:'学术研究',general:'通用工程'};
function renderTemplates(){
 const counts={all:templates.length,finance:0,academic:0,general:0};
 for(const t of templates){const c=t.category||'general';if(c in counts)counts[c]++;}
 for(const id of categoryTabs){
  const btn=$(`template-filter-${id}`);
  if(btn){btn.querySelector('span').textContent=`${categoryNames[id]} · ${counts[id]}`;btn.setAttribute('aria-pressed',String(id===templateFilter));}
 }
 const shown=templates.filter(t=>templateFilter==='all'||(t.category||'general')===templateFilter);
 $('template-grid').replaceChildren(...shown.map(template=>templateCard(template,template.id===templateId,()=>{
  if(template.id!==templateId){templateId=template.id;renderTemplates();applyPaperStyle();changed();}
  $('template-dialog').close();
 },thumbnailLanguage)));
 $('template-name').textContent=templates.find(t=>t.id===templateId)?.name||templateId;
}
$('template-language').onchange=()=>{thumbnailLanguage=$('template-language').value;renderTemplates();};
for(const id of categoryTabs)$(`template-filter-${id}`).onclick=()=>{templateFilter=id;renderTemplates();};
$('template-button').onclick=()=>{const active=templates.find(t=>t.id===templateId);templateFilter=active?.category||'all';renderTemplates();$('template-dialog').showModal();};$('template-close').onclick=()=>$('template-dialog').close();
$('open-button').onclick=()=>$('file-input').click();
$('file-input').onchange=async event=>{const file=event.target.files[0];if(!file)return;try{if(file.size>200000)throw new Error('文件超过 200 KB，请精简后导入。');const text=await file.text();mountEditor(text);value=text;sourceName=file.name;$('document-name').textContent=sourceName;applyPaperStyle();changed();}catch(e){error('无法导入这份文件，当前内容已保留。',e.message);}event.target.value='';};
$('recovery-source').oninput=()=>{value=$('recovery-source').value;changed();};
$('retry-editor').onclick=()=>{try{mountEditor(value);applyPaperStyle();changed();}catch(e){$('recovery-reason').textContent=e.message;}};
function renderLogos(){const query=$('logo-search').value.toLowerCase(),kind=$('logo-category').value,fragment=document.createDocumentFragment();const found=logos.filter(x=>{if(kind==='school')return x.category==='school'||x.storage==='schools';if(kind==='custom')return x.storage==='custom'||x.custom;if(kind==='brand')return (x.category!=='school'&&x.storage!=='schools'&&x.storage!=='custom'&&!x.custom);return true;}).filter(x=>`${x.id} ${x.name} ${(x.aliases||[]).join(' ')}`.toLowerCase().includes(query));found.forEach(logo=>{const b=button({label:logo.name,variant:'card'}),img=document.createElement('img'),label=document.createElement('span');b.replaceChildren();img.src='/assets/logos/'+encodeURIComponent(logo.file);img.alt='';label.textContent=logo.name;b.append(img,label);b.onclick=()=>command(()=>{editor.insertLogo(logo.id,Number($('insert-logo-size').value));$('logo-dialog').close();});fragment.append(b);});$('logo-list').replaceChildren(fragment);$('logo-empty').hidden=found.length>0;}
$('logo-search').oninput=renderLogos;$('logo-category').onchange=renderLogos;
$('logo-toggle').onclick=()=>{$('logo-dialog').showModal();$('logo-search').focus();};$('logo-close').onclick=()=>$('logo-dialog').close();
function command(action){try{action();}catch(e){error('暂时无法完成此编辑。',e.message);}}
$('bold-button').onclick=()=>command(()=>editor.toggleBold());
let linkSelection=null;
$('link-button').onclick=()=>{
 const isLink=editor.editor.isActive('link');
 linkSelection={...editor.editor.state.selection.toJSON(),isLink};
 const {from,to}=linkSelection;
 $('link-text').value=editor.editor.state.doc.textBetween(from,to,' ');
 $('link-text').disabled=from!==to||isLink;
 $('link-url').value=editor.editor.getAttributes('link').href||'';
 $('link-remove').hidden=!isLink;$('link-error').hidden=true;
 $('link-dialog').showModal();(from===to&&!isLink?$('link-text'):$('link-url')).focus();
};
$('link-cancel').onclick=()=>$('link-dialog').close();
$('link-remove').onclick=()=>command(()=>{editor.editor.commands.setTextSelection(linkSelection);editor.unsetLink();$('link-dialog').close();});
$('link-form').onsubmit=event=>{
 event.preventDefault();const url=$('link-url').value.trim(),text=$('link-text').value.trim();
 const insert=linkSelection.from===linkSelection.to&&!linkSelection.isLink;
 if(!/^(https?:\/\/|mailto:)/i.test(url)||(insert&&!text)){$('link-error').textContent=insert&&!text?'请输入显示文字。':'链接请以 https://、http:// 或 mailto: 开头。';$('link-error').hidden=false;return;}
 command(()=>{editor.editor.commands.setTextSelection(linkSelection);if(insert)editor.editor.chain().focus().insertContent({type:'text',text,marks:[{type:'link',attrs:{href:url}}]}).run();else editor.setLink(url);$('link-dialog').close();});
};
$('undo-button').onclick=()=>editor.undo();$('redo-button').onclick=()=>editor.redo();
$('selection-size').onchange=()=>command(()=>editor.setFontSize($('selection-size').value?Number($('selection-size').value):null));
$('logo-size').onchange=()=>command(()=>editor.setLogoSize(Number($('logo-size').value)));
$('logo-size').onkeydown=e=>{if(e.key==='Enter')e.target.blur();};
$('add-block').onchange=()=>{if($('add-block').value)command(()=>editor.insertBlock($('add-block').value));$('add-block').value='';};
for(const id of ['bold-button','undo-button','redo-button','link-button','logo-toggle'])$(id).onmousedown=e=>e.preventDefault();
window.addEventListener('beforeunload',e=>{if(token&&saved!==revision){e.preventDefault();e.returnValue='';}});
document.addEventListener('keydown',e=>{if((e.ctrlKey||e.metaKey)&&e.key==='Enter'){e.preventDefault();sync();}});
function selection(info){$('bold-button').setAttribute('aria-pressed',String(!!info.bold));$('link-button').setAttribute('aria-pressed',String(!!info.isLink));$('selection-size').value=info.fontSize?String(info.fontSize):'';$('logo-size').disabled=!info.isLogo;$('logo-size').value=String(info.logoSize||16);$('selection-hint').textContent=info.isLogo?'已选中图标，可调整大小':'选中文字设置格式；点击图标可调整大小';}
(async()=>{try{const response=await fetch('/api/session');if(!response.ok)throw new Error('无法连接本机编辑服务');const session=await response.json();token=session.token;value=session.source;sourceName=session.source_name;$('document-name').textContent=sourceName;logos=session.logos||[];templates=session.templates||[];templateId=session.template_id||'classic';paper=session.paper||'a4';saved=revision;$('download-source').disabled=false;
 if(!templates.some(t=>t.id===templateId))throw new Error('模板目录不匹配，请重启编辑服务。');
 $('pages').value=session.default_pages||1;$('font-size').value=session.font_size||10.5;$('paper-size').value=paper;
 try{mountEditor(value);}catch(e){recoverSource(value,e.message);}
 for(const id of ['open-button','template-button','font-size','paper-size'])$(id).disabled=false;
 renderTemplates();renderLogos();applyPaperStyle();
 const sizing=new ResizeObserver(scale);sizing.observe($('editor-host'));sizing.observe($('preview-host').parentElement);
 document.fonts.ready.then(scale);status();sync();
 }catch(e){error('编辑器暂时无法载入。可先导出原稿保留内容，再按提示处理。',e.message);$('save-state').textContent='需要处理';}})();
