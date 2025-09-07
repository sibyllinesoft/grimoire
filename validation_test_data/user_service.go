
package main

import (
    "encoding/json"
    "net/http"
    "time"
    "github.com/gorilla/mux"
    "go.uber.org/zap"
)

type User struct {
    ID        uint      `json:"id"`
    Name      string    `json:"name"`
    Email     string    `json:"email"`
    CreatedAt time.Time `json:"created_at"`
}

type UserService struct {
    logger *zap.Logger
}

func (s *UserService) CreateUser(w http.ResponseWriter, r *http.Request) {
    var user User
    if err := json.NewDecoder(r.Body).Decode(&user); err != nil {
        s.logger.Error("Failed to decode request", zap.Error(err))
        http.Error(w, "Invalid request", http.StatusBadRequest)
        return
    }

    user.CreatedAt = time.Now()
    w.Header().Set("Content-Type", "application/json")
    w.WriteHeader(http.StatusCreated)
    json.NewEncoder(w).Encode(user)
}

func main() {
    logger, _ := zap.NewProduction()
    service := &UserService{logger: logger}
    
    r := mux.NewRouter()
    r.HandleFunc("/users", service.CreateUser).Methods("POST")
    
    http.ListenAndServe(":8080", r)
}
