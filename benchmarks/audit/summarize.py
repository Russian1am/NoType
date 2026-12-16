from stats import *
import re,csv
def row(*args):print('| '+' | '.join(str(x) for x in args)+' |',file=out)
def w(*args):print(*args,file=out)
variants=['pre','post']
def pair(fn):return [fn(d) for d in variants]
def numbers(v,k=3):
 return [f'{x:,.{k}f}'.replace(',',' ') for x in v]
def pct(v):
 a,b=v
 return '—' if not a else f'{(b/a-1)*100:+.2f}%'
def line(name,v,k=3):
 row(name,*numbers(v,k),pct(v))
def proc(d,w=300,pat='alternate'):
 return data(d,f'{pat}-{w}-*.txt')
def heap(d,k):
 return S.median([float(re.search(k+r': ([.\d]+)',p.read_text()).group(1)) for p in Path(d).glob('heap?')])
def binary_size(d):
    binary=Path(d)/'vektortype'
    return binary.stat().st_size if binary.is_file() else int((Path(d)/'size.txt').read_text())
def loc(root):return sum(len(f.read_bytes().splitlines()) for f in Path(root).rglob('*.rs'))
def csvdata(d):
 return [{l[0]:l[1:] for l in csv.reader(open(Path(d)/f)) if l[0]!='metric'} for f in ['results.csv','second.csv','third.csv']]
def series(d,k):return [float(t[k][0]) for t in csvdata(d)]
def handlers(d):return proc(d)['press_us']
def windows(d,k):return data(d,'paired.tsv')[k]
with open("D","w") as out:
 w('''## D. Сводные показатели

Основной сценарий тренировки — чередующиеся прогоны задания на 300 слов с регулярными ошибками. Для старта и простоя — стандартные 25 слов, без инструментирования. PSS распределяет общие страницы между процессами, RSS учитывает их целиком. В последнем столбце знак плюс означает рост величины. При нуле в знаменателе процент не определён.

| Метрика | До | После | Изменение |
|---|---:|---:|---:|''')
 for k,n in [('startup_to_window_ms','Создание окна, мс'),('startup_to_input_ready_ms','Готовность к вводу, мс'),('startup_to_first_draw_ms','Первый snapshot, мс'),('pss_mib','RAM в простое, PSS МиБ'),('rss_mib','RAM в простое, RSS МиБ')]:
  line(n,pair(lambda d:S.median(windows(d,k))))
 for k,n in [('active_Pss','RAM при тренировке, PSS МиБ'),('active_Rss','RAM при тренировке, RSS МиБ')]:
  line(n,pair(lambda d:S.median(proc(d)[k])/1024))
 line('Пиковая RAM, наибольший VmHWM, МиБ',pair(lambda d:max(proc(d)['peak_kib'])/1024))
 line('CPU в простое, % ядра',pair(lambda d:float(csvdata(d)[0]['idle_cpu_percent'][0])))
 line('CPU при тренировке, % ядра',pair(lambda d:S.median(proc(d)['cpu'])))
 for k,n,div in [('press_us','обработчик нажатия, мкс',1),('release_us','отпускание, мкс',1),('draw_us','тело snapshot, мкс',1),('snapshot_us','нажатие → конец snapshot, мс',1000),('frame_us','нажатие → after-paint, мс',1000)]:
  for i,q in enumerate(['Среднее','Медиана','P95','P99']):
   line(f'{q} · {n}',pair(lambda d:metrics(proc(d)[k])[i]/div))
 line('Вызовы выделения памяти, heaptrack',pair(lambda d:heap(d,'calls to allocation functions')),0)
 line('Временные выделения',pair(lambda d:heap(d,'temporary memory allocations')),0)
 line('Пик кучи, МБ',pair(lambda d:heap(d,'peak heap memory consumption')),2)
 line('Остаток к выходу, МБ',pair(lambda d:heap(d,'total memory leaked')),2)
 line('Бинарный файл release, байт',pair(binary_size),0)
 line('Строки Rust, включая тесты и примеры',[loc(x) for x in ['base','current']],0)
 w('''
Ускорение отдельной операции — время до, делённое на время после. Сокращение времени в процентах — 100 × (1 − после / до). Поэтому положительное сокращение в приложении C соответствует отрицательному изменению в D. Общего среднего ускорения не вычисляю.

### Повторяемость и масштаб

Медианы по каждой из трёх независимых серий release, в порядке выполнения внутри версии. В каждой серии заново создавалась БД. Последние две серии проведены в порядке до → после → после → до. «×» сравнивает медианы трёх медиан.

| Операция | До | После | × |
|---|---|---|---:|''')
 for k,name in zip(list(csvdata('pre')[0])[:10],['Открытие VTC, мс','Слово, мкс','Блок 14 слов, мс','Обновление навыков, мкс','Ядро press + release, мкс','100 событий SQLite, мс','Открытие + профиль, 10 тыс. событий, мс','100 тыс., мс','1 млн, мс','10 млн, мс']):
  v=pair(lambda d:series(d,k));row(name,*[' / '.join(numbers(x,5)) for x in v],f'{S.median(v[0])/S.median(v[1]):.2f}')
 w('''
Для проверки масштабирования модель обучалась на первых 10, 1000 и 12 000 словах одного RU-словаря. Получилось 18, 1828 и 5221 разных навыков. Для контрольных точек использовались цели вдвое длиннее позиции. Время в мкс. «Сборка» относится к компиляции полного VTC в памяти.

| Операция | До P50 | После P50 | До P95 | После P95 | Ускорение P50 |
|---|---:|---:|---:|---:|---:|''')
 for k in data('pre','scale*.txt'):
  vals=pair(lambda d:metrics(data(d,'scale*.txt')[k]))
  name=k.replace('compile','Сборка').replace('weak_','Фокус · ').replace('pick_','Слово · ').replace('block_','Блок 25 · ').replace('checkpoint_','Снимок на позиции ')
  row(name,*numbers([v[i]/1000 for i in [1,2] for v in vals]),f'{vals[0][1]/vals[1][1]:.2f}×')
 w('''
### Две серии GTK

Первая серия — три запуска каждой длины на версию, сначала исходная сборка. Проверочная — четыре запуска каждой длины на версию с чередованием порядка. В каждой ячейке с задержкой указаны среднее / P50 / P95 / P99. CPU указан по медиане процессов.

| Слов | Серия | Версия | Нажатий | Обработчик, мкс | До after-paint, мс | CPU, % |
|---:|---|---|---:|---|---|---:|''')
 for wds in [10,25,300]:
  for stage in ['frame','alternate']:
   for d in variants:
    a=proc(d,wds,stage)
    assert len(a['press_us'])==len(a['frame_us'])==len(a['draw_us'])==len(a['release_us'])
    row(wds,'первая' if stage=='frame' else 'проверочная','до' if d=='pre' else 'после',len(a['press_us']),' / '.join(numbers(metrics(a['press_us']),2)),' / '.join(numbers([v/1000 for v in metrics(a['frame_us'])])),f"{S.median(a['cpu']):.2f}")
 w('''
### Старт и пакетная подача событий

40 процессов на версию, попеременно. Последние три строки — распределение отдельных внутрипроцессных квантилей press и release при подаче всего блока за один проход GTK. Это не распределение разнесённых по кадрам нажатий.

| Метрика | До P50 | После P50 | До P95 | После P95 | До P99 | После P99 |
|---|---:|---:|---:|---:|---:|---:|''')
 for k in data('pre','paired.tsv'):
  row(k,*numbers([metrics(windows(d,k))[i] for i in [1,2,3] for d in variants],4))
