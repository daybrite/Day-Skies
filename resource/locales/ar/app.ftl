# Day Skies — العربية (RTL)

app_title = Day Skies
app_tagline = الطقس

city_san_francisco = سان فرانسيسكو
city_new_york = نيويورك
city_london = لندن
city_tokyo = طوكيو
city_sydney = سيدني

cond_clear = صافٍ
cond_partly_cloudy = غائم جزئياً
cond_cloudy = غائم
cond_fog = ضباب
cond_drizzle = رذاذ
cond_rain = مطر
cond_snow = ثلج
cond_thunder = عواصف رعدية

weather_now = الآن
weather_hilo = العظمى { $high }° الصغرى { $low }°
weather_hilo_spoken = العظمى { $high }°، الصغرى { $low }°
weather_hourly = التوقعات بالساعة
weather_10day = توقعات ١٠ أيام
weather_today = اليوم

day_sun = الأحد
day_mon = الإثنين
day_tue = الثلاثاء
day_wed = الأربعاء
day_thu = الخميس
day_fri = الجمعة
day_sat = السبت

detail_feels = الإحساس الفعلي
detail_humidity = الرطوبة
detail_wind = الرياح
detail_uv = مؤشر الأشعة
detail_sunrise = الشروق
detail_sunset = الغروب
detail_pressure = الضغط الجوي

weather_loading = جارٍ التحميل…
weather_error = تعذّر تحميل الطقس
data_attribution = بيانات الطقس من Open-Meteo.com
data_mock = بيانات وهمية · وضع اللقطات

# الإعدادات
settings_units_section = الوحدات
settings_unit_label = درجة الحرارة
unit_celsius = مئوية
unit_fahrenheit = فهرنهايت
settings_server_section = خادم الطقس
settings_host_label = المضيف
settings_host_hint = تُرسل الطلبات إلى هذا الخادم المتوافق مع Open-Meteo — أدخل الوكيل الخاص بك، أو اترك الافتراضي.
settings_weather = الطقس
settings_weather_subtitle = الوحدات وخادم الطقس
settings_cities = المدن
settings_cities_count = { $count ->
    [zero] لا مدن
    [one] مدينة واحدة
    [two] مدينتان
    [few] { $count } مدن
   *[other] { $count } مدينة
}
settings_refresh = تحديث

# صفحة إدارة المدن
cities_list_section = مدنك
cities_add_section = إضافة مدينة
cities_preset_label = اختر مدينة
cities_add_preset = إضافة المحددة
cities_name_label = الاسم
cities_lat_label = خط العرض
cities_lon_label = خط الطول
cities_save = حفظ
cities_clear = مسح
cities_edit = تعديل
cities_remove = إزالة
cities_edit_city = تعديل { $name }
cities_remove_city = إزالة { $name }
cities_location_section = الموقع الحالي
cities_use_location = استخدام موقعي الحالي
cities_my_location = موقعي
city_custom = { $name }
city_paris = باريس
city_berlin = برلين
city_cairo = القاهرة
city_singapore = سنغافورة
city_toronto = تورونتو
cities_status_saved = تم الحفظ
cities_status_removed = تمت الإزالة
cities_status_exists = موجودة في قائمتك بالفعل
cities_status_bad_coords = أدخل خط عرض بين -90 و90 وخط طول بين -180 و180
cities_status_need_name = أدخل اسم المدينة
cities_status_locating = جارٍ تحديد موقعك…
cities_status_located = تمت إضافة الموقع
cities_status_permission = لم يُمنح إذن الوصول إلى الموقع
cities_status_location_failed = تعذر تحديد الموقع: { $error }

# الإعدادات — قسم حول

# إعدادات اللغة والمظهر + اسم اللغة (res::locales::ALL)
language_name = العربية

open_in_new_window = فتح في نافذة جديدة

# Home Screen weather widget (also generates native Swift resources).
widget_title = الطقس
widget_description = الطقس الحالي وتوقعات الساعات القادمة لمدينة محفوظة.
widget_city = المدينة
widget_empty = افتح Day Skies لإضافة مدينة.
widget_high = العظمى
widget_low = الصغرى
widget_updated = آخر تحديث
widget_unavailable = التوقعات غير متاحة

weather_refreshing = جارٍ التحديث…
weather_refresh_failed = تعذّر التحديث. تُعرض التوقعات السابقة.
weather_percent = { $value }٪
weather_high_temp = العظمى { $value }°
weather_low_temp = الصغرى { $value }°
weather_precip_chance = احتمال الهطول { $value }٪
weather_wind = { $value } كم/س
weather_pressure = { $value } هكتوباسكال
