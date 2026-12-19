import { terms, termsVersion } from './terms.js';
import mitLicense from '../LICENSE?raw';
export function attachSetup({root,text,onLanguage,onComplete,onError}) {
 const doc=root.ownerDocument;
 root.replaceChildren();
 const form=doc.createElement('form');form.className='setup-card';
 const heading=doc.createElement('h1'), languageLabel=doc.createElement('label'), languageText=doc.createElement('span'), select=doc.createElement('select');
 select.id='setup-language';select.name='language';
 for(const [value,label] of [['tr','Türkçe'],['en','English']]){const option=doc.createElement('option');option.value=value;option.textContent=label;select.append(option);}
 languageLabel.append(languageText,select);
 const content=doc.createElement('div');content.className='setup-terms';content.tabIndex=0;
 const acceptLabel=doc.createElement('label'),accept=doc.createElement('input'),acceptText=doc.createElement('span');accept.type='checkbox';accept.id='setup-accept';acceptLabel.append(accept,acceptText);
 const reportLabel=doc.createElement('label'),report=doc.createElement('input'),reportText=doc.createElement('span');report.type='checkbox';report.id='setup-diagnostics';reportLabel.append(report,reportText);
 acceptLabel.className=reportLabel.className='setup-choice';
 const submit=doc.createElement('button');submit.type='submit';submit.disabled=true;
 const error=doc.createElement('p');error.setAttribute('role','alert');
 form.append(heading,languageLabel,content,acceptLabel,reportLabel,error,submit);root.append(form);
 let resolve, busy=false, review=false;
 function render(){onLanguage(select.value);heading.textContent=text(review?'termsTitle':'setupTitle');languageText.textContent=text('setupLanguage');acceptText.textContent=text('acceptTerms');reportText.textContent=text('shareDiagnostics');submit.textContent=text(review?'close':'startBrowsing');
  acceptLabel.hidden=reportLabel.hidden=review;
  content.replaceChildren(...terms[select.value].flatMap(([title,description],index)=>{const h=doc.createElement(index?'h3':'h2'),p=doc.createElement('p');h.textContent=title;p.textContent=description;return[h,p];}));
  const mit=doc.createElement('details'),summary=doc.createElement('summary'),pre=doc.createElement('pre');summary.textContent='MIT License';pre.textContent=mitLicense;mit.append(summary,pre);content.append(mit);
 }
 select.onchange=()=>{accept.checked=false;submit.disabled=!review;render();content.scrollTop=0;};
 accept.onchange=()=>{submit.disabled=!accept.checked;};
 form.onsubmit=async event=>{event.preventDefault();if(busy||(!review&&!accept.checked))return;
  if(review){root.hidden=true;resolve?.();return;}
  busy=true;submit.disabled=select.disabled=accept.disabled=report.disabled=true;
  try{await onComplete({language:select.value,accepted:accept.checked,diagnostics:report.checked,termsVersion});root.hidden=true;resolve?.();}
  catch(failure){error.textContent=text('error.setupSave');onError(failure);}
  finally{busy=false;submit.disabled=!accept.checked;select.disabled=accept.disabled=report.disabled=false;}
 };
 root.onkeydown=event=>{if(event.key==='Escape'){event.preventDefault();if(review){root.hidden=true;resolve?.();}return;}if(event.key==='Tab'){const controls=[select,content,...(review?[]:[accept,report]),...(!submit.disabled?[submit]:[])];if(event.shiftKey&&doc.activeElement===controls[0]){event.preventDefault();controls.at(-1).focus();}else if(!event.shiftKey&&doc.activeElement===controls.at(-1)){event.preventDefault();controls[0].focus();}}};
 return {open(language,{readOnly=false}={}){review=readOnly;select.value=language==='tr'?'tr':'en';accept.checked=report.checked=false;submit.disabled=!review;error.textContent='';render();root.hidden=false;select.focus();return new Promise(done=>{resolve=done;});}};
}
