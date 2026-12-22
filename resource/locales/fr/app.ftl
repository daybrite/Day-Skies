# Day Skies — Français

app_title = Day Skies
app_tagline = Météo

city_san_francisco = San Francisco
city_new_york = New York
city_london = Londres
city_tokyo = Tokyo
city_sydney = Sydney

cond_clear = Dégagé
cond_partly_cloudy = Partiellement nuageux
cond_cloudy = Nuageux
cond_fog = Brouillard
cond_drizzle = Bruine
cond_rain = Pluie
cond_snow = Neige
cond_thunder = Orages

weather_now = Maint.
weather_hilo = Max { $high }° Min { $low }°
weather_hilo_spoken = Maximum { $high }°, minimum { $low }°
weather_hourly = PRÉVISIONS HORAIRES
weather_10day = PRÉVISIONS SUR 10 JOURS
weather_today = Aujourd’hui

day_sun = dim.
day_mon = lun.
day_tue = mar.
day_wed = mer.
day_thu = jeu.
day_fri = ven.
day_sat = sam.

detail_feels = Ressenti
detail_humidity = Humidité
detail_wind = Vent
detail_uv = Indice UV
detail_sunrise = Lever du soleil
detail_sunset = Coucher du soleil
detail_pressure = Pression

weather_loading = Chargement…
weather_error = Impossible de charger la météo
data_attribution = Données météo par Open-Meteo.com
data_mock = Données fictives · mode capture

# Réglages
settings_units_section = Unités
settings_unit_label = Température
unit_celsius = Celsius
unit_fahrenheit = Fahrenheit
settings_server_section = Serveur météo
settings_host_label = Hôte
settings_host_hint = Les requêtes vont vers ce serveur compatible Open-Meteo — indiquez votre propre proxy, ou laissez la valeur par défaut.
settings_weather = Météo
settings_weather_subtitle = Unités, serveur météo
settings_cities = Villes
settings_cities_count = { $count ->
    [one] 1 ville
   *[other] { $count } villes
}
settings_refresh = Actualiser

# Page de gestion des villes
cities_list_section = Vos villes
cities_add_section = Ajouter une ville
cities_preset_label = Choisir une ville
cities_add_preset = Ajouter la sélection
cities_name_label = Nom
cities_lat_label = Latitude
cities_lon_label = Longitude
cities_save = Enregistrer
cities_clear = Effacer
cities_edit = Modifier
cities_remove = Supprimer
cities_edit_city = Modifier { $name }
cities_remove_city = Supprimer { $name }
cities_location_section = Position actuelle
cities_use_location = Utiliser ma position
cities_my_location = Ma position
city_custom = { $name }
city_paris = Paris
city_berlin = Berlin
city_cairo = Le Caire
city_singapore = Singapour
city_toronto = Toronto
cities_status_saved = Enregistré
cities_status_removed = Supprimé
cities_status_exists = Déjà dans votre liste
cities_status_bad_coords = Saisissez une latitude entre -90 et 90 et une longitude entre -180 et 180
cities_status_need_name = Saisissez un nom de ville
cities_status_locating = Recherche de votre position…
cities_status_located = Position ajoutée
cities_status_permission = L'accès à la position n'a pas été accordé
cities_status_location_failed = Échec de la localisation : { $error }

# Réglages — section À propos

# Réglages langue / apparence + le nom de la langue (res::locales::ALL)
language_name = Français

open_in_new_window = Ouvrir dans une nouvelle fenêtre

# Home Screen weather widget (also generates native Swift resources).
widget_title = Météo
widget_description = Les conditions actuelles et les prochaines heures pour une ville enregistrée.
widget_city = Ville
widget_empty = Ouvrez Day Skies pour ajouter une ville.
widget_high = Maximum
widget_low = Minimum
widget_updated = Mise à jour
widget_unavailable = Prévisions indisponibles

weather_refreshing = Actualisation…
weather_refresh_failed = Échec de l’actualisation. Les prévisions précédentes restent affichées.
weather_percent = { $value } %
weather_high_temp = Maximum { $value }°
weather_low_temp = Minimum { $value }°
weather_precip_chance = Risque de précipitations : { $value } %
weather_wind = { $value } km/h
weather_pressure = { $value } hPa
