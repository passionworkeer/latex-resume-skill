import test from 'node:test';
import assert from 'node:assert/strict';
import {columnSplit,logoDimensions,TEX_PT,applyTemplate} from '../frontend/layout.js';
test('section boundary stays stable when formatting changes',()=>{
 assert.equal(columnSplit([]),null);assert.equal(columnSplit([40]),null);
 assert.equal(columnSplit([10,80,50,20]),2);assert.equal(columnSplit([10,10,10]),1);
});
test('non-square logos use the same height and width cap as includegraphics',()=>{
 assert.deepEqual(logoDimensions(24,1),{width:24*TEX_PT,height:24*TEX_PT});
 const wide=logoDimensions(24,4);assert.equal(wide.width,64*TEX_PT);assert.equal(wide.height,16*TEX_PT);
 assert.equal(logoDimensions(24,.5).width,12*TEX_PT);
});

test('serif and structural template metrics reach the editable paper',()=>{
 const properties={};const host={dataset:{},style:{setProperty:(key,value)=>properties[key]=value}};
 const layout={font_family:'serif',entry_style:'stacked',header_align:'right',section_style:'double',line_ratio:1.3,name_size:24,name_line:29,section_size:12,section_line:16,section_before:9,section_after:4,entry_before:4,colors:{bodygray:'#262626',stronggray:'#123456',mutedgray:'#666666',linkblue:'#123456'},margins:{top:12,bottom:12,left:15,right:15}};
 applyTemplate(host,layout,10.5,'letter');
 assert.deepEqual(host.dataset,{listAlign:'justify',fontFamily:'serif',entryStyle:'stacked',headerAlign:'right',sectionStyle:'double',paper:'letter'});
 assert.equal(properties['--page-left'],'15mm');assert.equal(properties['--body-size'],`${10.5*TEX_PT}px`);assert.equal(properties['--muted-color'],'#666666');
 applyTemplate(host,{...layout,font_family:'sans',header_align:'center',section_style:'plain',entry_style:'inline'},11);
 assert.equal(host.dataset.fontFamily,'sans');assert.equal(host.dataset.entryStyle,'inline');assert.equal(host.dataset.paper,'a4');
});
