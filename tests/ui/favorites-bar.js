import '../../src/style.css';
import '../../src/settings.css';
import { attachFavoritesBar } from '../../src/favorites-bar.js';
import { attachFavoriteEditor } from '../../src/favorites-editor.js';
import { createFavoriteIcons } from '../../src/favorite-icons.js';
import { favoriteUrl } from '../../src/favorites-ui.js';
import { translate } from '../../src/i18n.js';
const $=id=>document.getElementById(id);
const text=(key,vars)=>translate('tr',key,vars);
let favorites=[];
const png='data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aZioAAAAASUVORK5CYII=';
const createIcon=createFavoriteIcons(async()=>png);
const editor=attachFavoriteEditor({form:$('fixture-editor'),text,onError:console.error,onClose:()=>{$('opened').textContent='Düzenleme kapandı';},onSave:async({original,url,title})=>{const item=favorites.find(item=>item.url===original);item.url=favoriteUrl(url);item.title=title.trim()||new URL(url).hostname;render();return true;}});
const module=attachFavoritesBar({bar:$('favorites-bar'),items:$('favorites-bar-items'),empty:$('favorites-bar-empty'),more:$('favorites-bar-more'),menu:$('favorites-overflow-menu'),list:$('favorites-overflow-list'),backdrop:$('favorites-overflow-backdrop'),all:$('favorites-overflow-all'),text,onError:console.error,createIcon,onEdit:item=>editor.open(item),onMenuChange:async open=>{$('fixture-page').style.visibility=open?'hidden':'visible';return true;},onOpen:async(url,newTab)=>{$('opened').textContent=(newTab?'Yeni sekme: ':'Açıldı: ')+url;},onAll:()=>{$('opened').textContent='Tüm kayıtlar';return module.close();}});
function render(){const visible=$('show-bar').checked;document.body.dataset.favoritesBar=String(visible);module.update(favorites,visible);}
function reset(){favorites=Array.from({length:Math.max(0,Math.min(500,Number($('count').value)))},(_,i)=>({title:i===0?'Brix Business Management':`${i+1}. Örnek sık kullanılan sayfa`,url:`https://example.com/page-${i+1}`}));render();}
$('edit-first').onclick=()=>editor.open(favorites[0]);
$('show-bar').onchange=render;$('count').oninput=reset;reset();
