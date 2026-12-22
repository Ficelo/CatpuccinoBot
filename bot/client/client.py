import requests

class Client:

    def __init__(self, base_url):
        self.base_url = base_url
        self.session = requests.Session()

        self.session.headers.update({
            "Content-Type" : "application/json"
            })

    def _request(self, method, endpoint, **kwargs):

        url = f"{self.base_url}{endpoint}"

        response = self.session.request(method, url, **kwargs)

        if response.status_code == 404:
            return None

        try:
            response.raise_for_status()
        except requests.exceptions.HTTPError as err:
            raise Exception(f"API error: {response.status_code} - {response.text}") from err

        if response.headers.get("Content-Type", "").startswith("application/json"):
            return response.json()
        return response.text 

    def get(self, endpoint, params=None):
        return self._request("GET", endpoint, params=params)

    def post(self, endpoint, json=None):
        return self._request("POST", endpoint, json=json)

    # NEEDS TO BE REMADE FOR NEW API
    def is_message_in_quotes(self, id):
        response = self.get(f"/quotes", params = {"id" : str(id) });
        return response.get("exists", False) 

    # NEEDS TO BE REMADE FOR NEW API
    def add_quote(self, messageId, text):
        message = self.post(f"/quotes", {"id" : str(messageId), "text" : text})
        return message

    def get_person_by_discord_name(self, discord_name):
        return self.get(f"/persons/discord/{discord_name}")

    def create_person_from_discord_name(self, discord_name):
        new_person = {"discord_name": discord_name}
        return self.post(f"/persons", new_person)
